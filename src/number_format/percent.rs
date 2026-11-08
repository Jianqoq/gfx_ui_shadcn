//! Source-default percentage formatting. Locale data is prepared, never inferred from samples.
#[cfg(test)]
mod tests;
use super::{NumberLocale, decimal, percent_data as data, symbols::SymbolsProvider};
use fixed_decimal::{Sign, SignedRoundingMode, UnsignedRoundingMode};
use icu_decimal::{
    DecimalFormatter,
    provider::{DecimalDigitsV1, DecimalSymbolsV1},
};
use icu_locale_core::DataLocale;
use icu_locale_fallback::LocaleFallbacker;
use icu_provider::prelude::*;
use std::cell::RefCell;

pub(super) enum Affix {
    Literal(&'static str),
    Percent,
    Minus,
}
pub(super) struct Pattern {
    pub positive: (&'static [Affix], &'static [Affix]),
    pub negative: (&'static [Affix], &'static [Affix]),
    pub primary: u8,
    pub secondary: u8,
}
#[derive(Clone, Copy)]
pub(super) struct Specials {
    pub percent: &'static str,
    pub nan: &'static str,
    pub infinity: &'static str,
}
pub(super) enum RootSpecials {
    Alias(&'static str),
    Explicit(Specials),
}
pub(super) struct SpecialOverride {
    pub percent: Option<&'static str>,
    pub nan: Option<&'static str>,
    pub infinity: Option<&'static str>,
}
#[derive(Debug)]
struct Prepared {
    positive: (String, String),
    negative: (String, String),
    nan: &'static str,
    infinity: &'static str,
}
fn ancestry(locale: &DataLocale) -> Vec<DataLocale> {
    let fallbacker = LocaleFallbacker::new().for_config(Default::default());
    let mut fallback = fallbacker.fallback_for(*locale);
    let mut result = Vec::new();
    while !fallback.get().is_unknown() {
        result.push(*fallback.get());
        fallback.step();
    }
    result
}
fn policy(
    locale: &DataLocale,
    system: &str,
    minus: &str,
) -> Result<(Prepared, &'static Pattern), DataError> {
    let locales = ancestry(locale);
    let missing = || DataErrorKind::IdentifierNotFound.into_error();
    let latin = locales
        .iter()
        .find_map(|locale| {
            data::LATIN_SPECIALS
                .binary_search_by_key(&locale.to_string().as_str(), |(name, _)| *name)
                .ok()
                .map(|index| data::LATIN_SPECIALS[index].1)
        })
        .ok_or_else(missing)?;
    let pattern = locales
        .iter()
        .find_map(|locale| {
            [system, "latn"].into_iter().find_map(|system| {
                let key = format!("{locale}/{system}");
                data::LOCALE_PATTERNS
                    .binary_search_by_key(&key.as_str(), |(name, _)| *name)
                    .ok()
                    .map(|index| &data::PATTERNS[data::LOCALE_PATTERNS[index].1])
            })
        })
        .ok_or_else(missing)?;
    let direct = locales.iter().find_map(|locale| {
        let key = format!("{locale}/{system}");
        data::LOCALE_SPECIALS
            .binary_search_by_key(&key.as_str(), |(name, _)| *name)
            .ok()
            .map(|index| data::LOCALE_SPECIALS[index].1)
    });
    let mut selected = system;
    // Published resolved data already includes CLDR inheritance and draft policy.
    let mut specials = if let Some(specials) = direct {
        specials
    } else if system == "latn" {
        latin
    } else {
        loop {
            let index = data::ROOT_SPECIALS
                .binary_search_by_key(&selected, |(name, _)| *name)
                .map_err(|_| missing())?;
            match data::ROOT_SPECIALS[index].1 {
                RootSpecials::Alias("latn") => break latin,
                RootSpecials::Alias(next) => selected = next,
                RootSpecials::Explicit(value) => break value,
            }
        }
    };
    for locale in locales.iter().rev().filter(|_| direct.is_none()) {
        let key = format!("{locale}/{system}");
        if let Ok(index) =
            data::SPECIAL_OVERRIDES.binary_search_by_key(&key.as_str(), |(name, _)| *name)
        {
            let values = &data::SPECIAL_OVERRIDES[index].1;
            specials.percent = values.percent.unwrap_or(specials.percent);
            specials.nan = values.nan.unwrap_or(specials.nan);
            specials.infinity = values.infinity.unwrap_or(specials.infinity);
        }
    }
    let expand = |tokens: &[Affix]| {
        let mut result = String::new();
        for token in tokens {
            result.push_str(match token {
                Affix::Literal(value) => value,
                Affix::Percent => specials.percent,
                Affix::Minus => minus,
            });
        }
        result
    };
    Ok((
        Prepared {
            positive: (expand(pattern.positive.0), expand(pattern.positive.1)),
            negative: (expand(pattern.negative.0), expand(pattern.negative.1)),
            nan: specials.nan,
            infinity: specials.infinity,
        },
        pattern,
    ))
}
// Capture the actual successful ICU symbol request, including its numbering-system fallback.
// Parsing the requested tag again here could choose a different system from the decimal formatter.
#[derive(Default)]
struct PercentProvider(RefCell<Option<Prepared>>);
impl DataProvider<DecimalDigitsV1> for PercentProvider {
    fn load(&self, request: DataRequest) -> Result<DataResponse<DecimalDigitsV1>, DataError> {
        SymbolsProvider.load(request)
    }
}
impl DataProvider<DecimalSymbolsV1> for PercentProvider {
    fn load(&self, request: DataRequest) -> Result<DataResponse<DecimalSymbolsV1>, DataError> {
        let mut response: DataResponse<DecimalSymbolsV1> = SymbolsProvider.load(request)?;
        let symbols = response.payload.get();
        let minus = format!(
            "{}{}",
            symbols.minus_sign_prefix(),
            symbols.minus_sign_suffix()
        );
        let (prepared, pattern) = policy(request.id.locale, symbols.numsys(), &minus)?;
        let mut grouping_sizes = symbols.grouping_sizes;
        grouping_sizes.primary = pattern.primary;
        grouping_sizes.secondary = pattern.secondary;
        self.0.replace(Some(prepared));
        response
            .payload
            .with_mut(move |symbols| symbols.grouping_sizes = grouping_sizes);
        Ok(response)
    }
}
#[derive(Debug)]
pub(crate) struct DefaultPercentFormatter {
    inner: DecimalFormatter,
    prepared: Prepared,
}
impl DefaultPercentFormatter {
    pub fn new(locale: &NumberLocale) -> anyhow::Result<Self> {
        let provider = PercentProvider::default();
        let inner = DecimalFormatter::try_new_unstable(
            &provider,
            locale.resolve()?.into(),
            Default::default(),
        )?;
        let prepared = provider
            .0
            .into_inner()
            .ok_or_else(|| anyhow::anyhow!("ICU did not select percent symbols"))?;
        Ok(Self { inner, prepared })
    }
    /// The argument is a ratio, matching Intl's percent style (0.5 => 50%).
    pub fn format(&self, value: f64) -> String {
        let negative = value.is_sign_negative() && !value.is_nan();
        let number = if value.is_nan() {
            self.prepared.nan.to_owned()
        } else if value.is_infinite() {
            self.prepared.infinity.to_owned()
        } else {
            let mut number = decimal(value);
            number.multiply_pow10(2);
            number.round_with_mode(
                0,
                SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand),
            );
            number.absolute.trim_end();
            // Scaling 0.x by 100 shifts its visible bounds too; it must not request
            // three integer digits (000%, 002%) as a side effect of that arithmetic.
            number.absolute.trim_start();
            // Signs belong to the CLDR affix, not inside a prefix percent unit. This also
            // preserves negative zero and explicit patterns such as Somali's "% -number".
            number.sign = Sign::None;
            self.inner.format_to_string(&number)
        };
        let (prefix, suffix) = if negative {
            &self.prepared.negative
        } else {
            &self.prepared.positive
        };
        format!("{prefix}{number}{suffix}")
    }
}
