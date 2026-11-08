//! Complete sanctioned units use CLDR patterns around an already-rounded decimal.
//! Units do not own precision and never parse formatted numeric text back into a value.
mod data;
#[cfg(test)]
mod tests;
use super::{NumberFormatOptions, NumberStyle, NumberUnitDisplay};
use fixed_decimal::Decimal;
use icu_locale_core::DataLocale;
use icu_plurals::{PluralCategory, PluralRules};

pub(super) struct Record {
    forms: [&'static str; 6],
    per: Option<&'static str>,
    denominator: &'static str,
}
#[derive(Clone, Copy)]
pub(super) struct Spec<'a> {
    numerator: &'a str,
    denominator: Option<&'a str>,
    display: NumberUnitDisplay,
}
impl<'a> Spec<'a> {
    pub fn resolve(options: &'a NumberFormatOptions) -> anyhow::Result<Option<Self>> {
        let parts = options
            .unit
            .as_deref()
            .map(|unit| {
                let (numerator, denominator) = unit
                    .split_once("-per-")
                    .map_or((unit, None), |(n, d)| (n, Some(d)));
                anyhow::ensure!(
                    data::SIMPLE.binary_search(&numerator).is_ok()
                        && denominator.is_none_or(|d| data::SIMPLE.binary_search(&d).is_ok()),
                    "Invalid unit"
                );
                Ok(Self {
                    numerator,
                    denominator,
                    display: options.unit_display,
                })
            })
            .transpose()?;
        if options.style != NumberStyle::Unit {
            return Ok(None);
        }
        Ok(Some(parts.ok_or_else(|| {
            anyhow::anyhow!("Unit style requires unit")
        })?))
    }
}
#[derive(Debug)]
pub(super) struct Unit {
    forms: [String; 6],
    rules: PluralRules,
}
impl Unit {
    pub fn new(spec: Spec<'_>, locale: &DataLocale) -> anyhow::Result<Self> {
        let width = match spec.display {
            NumberUnitDisplay::Short => 0,
            NumberUnitDisplay::Narrow => 1,
            NumberUnitDisplay::Long => 2,
        };
        let fallbacker =
            icu_locale_fallback::LocaleFallbacker::new().for_config(Default::default());
        let mut fallback = fallbacker.fallback_for(*locale);
        let index = loop {
            if let Ok(index) = data::LOCALES
                .binary_search_by_key(&fallback.get().to_string().as_str(), |(tag, _)| *tag)
            {
                break index;
            }
            anyhow::ensure!(!fallback.get().is_unknown(), "No unit data for {locale}");
            fallback.step();
        };
        let (set, per) = data::LOCALES[index].1[width];
        let get = |name: &str| {
            data::NAMES
                .binary_search(&name)
                .ok()
                .map(|i| &data::RECORDS[data::SETS[set][i] as usize])
        };
        let numerator = get(spec.numerator).expect("all sanctioned units have resolved CLDR data");
        let direct = spec
            .denominator
            .and_then(|d| get(&format!("{}-per-{d}", spec.numerator)));
        let forms = if let Some(direct) = direct {
            direct.forms.map(str::to_owned)
        } else if let Some(denominator) = spec.denominator {
            let denominator = get(denominator).expect("validated denominator");
            // Prefer a grammatical per-unit form. Otherwise CLDR derives the denominator's
            // singular case (including German accusative), with its numeric slot removed.
            let per = denominator.per.map_or_else(
                || per.replace("{1}", denominator.denominator),
                str::to_owned,
            );
            numerator.forms.map(|form| per.replace("{0}", form))
        } else {
            numerator.forms.map(str::to_owned)
        };
        Ok(Self {
            forms,
            rules: super::plurals::cardinal(locale)?,
        })
    }
    pub fn format(&self, signed_number: &str, rounded: Option<&Decimal>) -> String {
        let category = rounded.map_or(PluralCategory::Other, |number| {
            self.rules.category_for(super::plurals::operands(number))
        });
        let index = match category {
            PluralCategory::Zero => 0,
            PluralCategory::One => 1,
            PluralCategory::Two => 2,
            PluralCategory::Few => 3,
            PluralCategory::Many => 4,
            PluralCategory::Other => 5,
        };
        // A pattern without {0}, e.g. Arabic singular, suppresses the numeric sign too.
        self.forms[index].replace("{0}", signed_number)
    }
}
