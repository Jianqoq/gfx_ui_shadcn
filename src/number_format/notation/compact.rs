//! Compiled CLDR compact patterns. Symbols and numbers remain distinct slots.
use super::{
    NumberCompactDisplay, NumberFormatOptions, PluralRules, Prepared, Rendered, Rounded, ancestry,
    data,
};
use fixed_decimal::Sign;
use icu_locale_core::DataLocale;
use icu_plurals::{PluralCategory, RawPluralOperands};
#[derive(Clone, Copy, Debug)]
pub(super) enum Part {
    Literal(&'static str),
    Number,
    Currency,
    Minus,
}
#[derive(Debug)]
pub(super) struct Pattern {
    pub positive: &'static [Part],
    pub negative: Option<&'static [Part]>,
    pub alpha_positive: Option<&'static [Part]>,
    pub alpha_negative: Option<&'static [Part]>,
}
pub(super) struct Forms {
    pub patterns: [usize; 6],
    pub exact_one: Option<usize>,
}
#[derive(Debug)]
pub(super) struct Bucket {
    pub magnitude: u8,
    pub exponent: u8,
    pub forms: usize,
}
#[derive(Debug)]
pub(in crate::number_format) struct Compact {
    series: &'static [Bucket],
    rules: PluralRules,
}
impl Compact {
    pub fn new(
        locale: &DataLocale,
        system: &str,
        options: &NumberFormatOptions,
        prepared: &Prepared,
    ) -> anyhow::Result<Self> {
        let currency = prepared
            .currency
            .as_ref()
            .and_then(|c| c.symbol())
            .is_some();
        let kind = if currency {
            2
        } else if options.compact_display == NumberCompactDisplay::Long {
            1
        } else {
            0
        };
        let index = ancestry(locale)
            .into_iter()
            .find_map(|tag| {
                [system, "latn"].into_iter().find_map(|system| {
                    data::COMPACT
                        .binary_search_by_key(&(tag.as_str(), system), |(name, system, _)| {
                            (*name, *system)
                        })
                        .ok()
                })
            })
            .ok_or_else(|| anyhow::anyhow!("Missing compact data for {locale}"))?;
        Ok(Self {
            series: data::SERIES[data::COMPACT[index].2[kind]],
            rules: super::super::plurals::cardinal(locale)?,
        })
    }
    fn bucket(&self, magnitude: i16) -> Option<&'static Bucket> {
        self.series
            .iter()
            .rev()
            .find(|bucket| i16::from(bucket.magnitude) <= magnitude)
    }
    pub fn exponent(&self, magnitude: i16) -> i16 {
        self.bucket(magnitude).map_or(0, |b| i16::from(b.exponent))
    }
    pub fn render(
        &self,
        number: String,
        rounded: &Rounded,
        negative: bool,
        sign: Sign,
        prepared: &Prepared,
    ) -> Rendered {
        let magnitude = rounded.number.absolute.nonzero_magnitude_start() + rounded.exponent;
        let Some(bucket) = self.bucket(magnitude).filter(|b| b.exponent != 0) else {
            return Rendered {
                text: number,
                sign,
                currency: false,
            };
        };
        let forms = &data::FORMS[bucket.forms];
        let operands = super::super::plurals::operands(&rounded.number);
        let raw = RawPluralOperands::from(operands);
        let exact_one = !negative && raw.i == 1 && raw.w == 0;
        let index = if exact_one { forms.exact_one } else { None }.unwrap_or_else(|| {
            forms.patterns[match self.rules.category_for(operands) {
                PluralCategory::Zero => 0,
                PluralCategory::One => 1,
                PluralCategory::Two => 2,
                PluralCategory::Few => 3,
                PluralCategory::Many => 4,
                PluralCategory::Other => 5,
            }]
        });
        let pattern = &data::PATTERNS[index];
        let symbol = prepared.currency.as_ref().and_then(|c| c.symbol());
        let alpha = symbol.is_some_and(|symbol| {
            pattern.positive.windows(2).any(|pair| match pair {
                [Part::Currency, Part::Number] => symbol.ends_with_letter(),
                [Part::Number, Part::Currency] => symbol.starts_with_letter(),
                _ => false,
            })
        });
        let positive = if alpha {
            pattern.alpha_positive.unwrap_or(pattern.positive)
        } else {
            pattern.positive
        };
        let negative_pattern = if alpha {
            pattern.alpha_negative.or(pattern.negative)
        } else {
            pattern.negative
        };
        let parts = if sign != Sign::None {
            negative_pattern.unwrap_or(positive)
        } else {
            positive
        };
        let embedded = sign != Sign::None && negative_pattern.is_some();
        let mut text = String::new();
        let mut currency = false;
        for part in parts {
            match part {
                Part::Literal(value) => text.push_str(value),
                Part::Number => text.push_str(&number),
                Part::Currency => {
                    currency = true;
                    if let Some(symbol) = symbol {
                        text.push_str(symbol.as_str());
                    }
                }
                Part::Minus => text.push_str(if sign == Sign::Positive {
                    &prepared.plus_sign
                } else {
                    &prepared.minus_sign
                }),
            }
        }
        Rendered {
            text,
            sign: if embedded { Sign::None } else { sign },
            currency,
        }
    }
}
