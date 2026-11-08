//! Official percent patterns and shared nonfinite/sign decoration data.
#[cfg(test)]
mod tests;
use super::{
    NumberFormatOptions, NumberGrouping, NumberLocale, NumberStyle, format::NumberFormatter,
    percent_data as data, symbols::SymbolsProvider,
};
use fixed_decimal::Sign;
use icu_decimal::provider::{DecimalDigitsV1, DecimalSymbolsV1};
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
pub(super) struct Prepared {
    pub currency: Option<super::currency::Currency>,
    pub system: String,
    pub minus_sign: String,
    pub plus_sign: String,
    positive: (String, String),
    negative: (String, String),
    plus: (String, String),
    pub nan: &'static str,
    pub infinity: &'static str,
}
impl Prepared {
    pub fn decorate(&self, number: &str, sign: Sign) -> String {
        let (prefix, suffix) = match sign {
            Sign::None => &self.positive,
            Sign::Negative => &self.negative,
            Sign::Positive => &self.plus,
        };
        format!("{prefix}{number}{suffix}")
    }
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
fn specials(locales: &[DataLocale], system: &str) -> Result<Specials, DataError> {
    let missing = || DataErrorKind::IdentifierNotFound.into_error();
    let latin = locales
        .iter()
        .find_map(|locale| {
            data::LATIN_SPECIALS
                .binary_search_by_key(&locale.to_string().as_str(), |(name, _)| *name)
                .ok()
                .map(|i| data::LATIN_SPECIALS[i].1)
        })
        .ok_or_else(missing)?;
    let direct = locales.iter().find_map(|locale| {
        let key = format!("{locale}/{system}");
        data::LOCALE_SPECIALS
            .binary_search_by_key(&key.as_str(), |(name, _)| *name)
            .ok()
            .map(|i| data::LOCALE_SPECIALS[i].1)
    });
    // Published resolved data already includes CLDR inheritance and draft policy.
    let mut selected = system;
    let mut symbols = if let Some(symbols) = direct {
        symbols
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
    if direct.is_none() {
        for locale in locales.iter().rev() {
            let key = format!("{locale}/{system}");
            if let Ok(index) =
                data::SPECIAL_OVERRIDES.binary_search_by_key(&key.as_str(), |(name, _)| *name)
            {
                let overlay = &data::SPECIAL_OVERRIDES[index].1;
                symbols.percent = overlay.percent.unwrap_or(symbols.percent);
                symbols.nan = overlay.nan.unwrap_or(symbols.nan);
                symbols.infinity = overlay.infinity.unwrap_or(symbols.infinity);
            }
        }
    }
    Ok(symbols)
}
fn pattern(locales: &[DataLocale], system: &str) -> Result<&'static Pattern, DataError> {
    locales
        .iter()
        .find_map(|locale| {
            [system, "latn"].into_iter().find_map(|system| {
                let key = format!("{locale}/{system}");
                data::LOCALE_PATTERNS
                    .binary_search_by_key(&key.as_str(), |(name, _)| *name)
                    .ok()
                    .map(|i| &data::PATTERNS[data::LOCALE_PATTERNS[i].1])
            })
        })
        .ok_or_else(|| DataErrorKind::IdentifierNotFound.into_error())
}
pub(super) struct NumberProvider {
    style: NumberStyle,
    grouping: NumberGrouping,
    currency: Option<super::currency::Spec>,
    prepared: RefCell<Option<Prepared>>,
}
impl NumberProvider {
    pub fn new(
        style: NumberStyle,
        grouping: NumberGrouping,
        currency: Option<super::currency::Spec>,
    ) -> Self {
        Self {
            style,
            grouping,
            currency,
            prepared: RefCell::new(None),
        }
    }
    pub fn finish(self) -> anyhow::Result<Prepared> {
        self.prepared
            .into_inner()
            .ok_or_else(|| anyhow::anyhow!("ICU did not select number symbols"))
    }
}
impl DataProvider<DecimalDigitsV1> for NumberProvider {
    fn load(&self, request: DataRequest) -> Result<DataResponse<DecimalDigitsV1>, DataError> {
        SymbolsProvider.load(request)
    }
}
impl DataProvider<DecimalSymbolsV1> for NumberProvider {
    fn load(&self, request: DataRequest) -> Result<DataResponse<DecimalSymbolsV1>, DataError> {
        // Currency separators are universal overrides. Apply only the authored fields
        // to the accepted numbering system; sparse ICU payloads omit default-system attributes.
        let overrides = self
            .currency
            .and_then(|currency| currency.separators(request.id.locale));
        let mut response = SymbolsProvider.with_separators(request, overrides)?;
        let symbols = response.payload.get();
        let locales = ancestry(request.id.locale);
        let special = specials(&locales, symbols.numsys())?;
        let minus = format!(
            "{}{}",
            symbols.minus_sign_prefix(),
            symbols.minus_sign_suffix()
        );
        let plus = format!(
            "{}{}",
            symbols.plus_sign_prefix(),
            symbols.plus_sign_suffix()
        );
        let mut grouping = symbols.grouping_sizes;
        if let Some((primary, secondary)) = self
            .currency
            .and_then(|currency| currency.grouping(request.id.locale, symbols.numsys()))
        {
            grouping.primary = primary;
            grouping.secondary = secondary;
        }
        let mut prepared = if self.style == NumberStyle::Percent {
            let pattern = pattern(&locales, symbols.numsys())?;
            grouping.primary = pattern.primary;
            grouping.secondary = pattern.secondary;
            let expand = |tokens: &[Affix], sign: &str| {
                let mut result = String::new();
                for token in tokens {
                    result.push_str(match token {
                        Affix::Literal(value) => value,
                        Affix::Percent => special.percent,
                        Affix::Minus => sign,
                    });
                }
                result
            };
            Prepared {
                currency: None,
                system: symbols.numsys().to_owned(),
                minus_sign: minus.clone(),
                plus_sign: plus.clone(),
                positive: (
                    expand(pattern.positive.0, &minus),
                    expand(pattern.positive.1, &minus),
                ),
                negative: (
                    expand(pattern.negative.0, &minus),
                    expand(pattern.negative.1, &minus),
                ),
                plus: (
                    expand(pattern.negative.0, &plus),
                    expand(pattern.negative.1, &plus),
                ),
                nan: special.nan,
                infinity: special.infinity,
            }
        } else {
            Prepared {
                currency: None,
                system: symbols.numsys().to_owned(),
                minus_sign: minus.clone(),
                plus_sign: plus.clone(),
                positive: (String::new(), String::new()),
                negative: (minus, String::new()),
                plus: (plus, String::new()),
                nan: special.nan,
                infinity: special.infinity,
            }
        };
        prepared.currency = self
            .currency
            .map(|spec| super::currency::Currency::new(spec, request.id.locale, symbols.numsys()))
            .transpose()?;
        if self.grouping == NumberGrouping::Always {
            grouping.min_grouping = 1;
        }
        self.prepared.replace(Some(prepared));
        response
            .payload
            .with_mut(move |symbols| symbols.grouping_sizes = grouping);
        Ok(response)
    }
}
/// Source-default Progress inputs are already ratios; the shared percent formatter scales once.
#[derive(Debug)]
pub(crate) struct DefaultPercentFormatter(NumberFormatter);
impl DefaultPercentFormatter {
    pub fn new(locale: &NumberLocale) -> anyhow::Result<Self> {
        Ok(Self(NumberFormatter::new(
            locale,
            &NumberFormatOptions {
                style: NumberStyle::Percent,
                ..Default::default()
            },
        )?))
    }
    pub fn format(&self, value: f64) -> String {
        self.0.format(value)
    }
}
