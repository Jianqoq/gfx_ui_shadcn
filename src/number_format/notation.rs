//! Notation chooses a scale and then rounds the original value at that scale.
//! A carry retries from the original decimal, never from an already-rounded coefficient.
mod compact;
mod data;
#[cfg(test)]
mod tests;
use super::{
    NumberCompactDisplay, NumberFormatOptions, NumberNotation, percent::Prepared,
    precision::Precision,
};
use compact::{Bucket, Forms, Part, Pattern};
use fixed_decimal::{Decimal, Sign};
use icu_locale_core::DataLocale;
use icu_plurals::{PluralOperands, PluralRules};

#[derive(Debug)]
pub(super) enum Notation {
    Standard,
    Exponent {
        engineering: bool,
        separator: &'static str,
        minus: String,
        digits: [char; 10],
    },
    Compact(compact::Compact),
}
#[derive(Debug)]
pub(super) struct Rounded {
    pub number: Decimal,
    pub exponent: i16,
}
pub(super) struct Rendered {
    pub text: String,
    pub sign: Sign,
    pub currency: bool,
}
pub(super) fn ancestry(locale: &DataLocale) -> Vec<String> {
    let fallbacker = icu_locale_fallback::LocaleFallbacker::new().for_config(Default::default());
    let mut fallback = fallbacker.fallback_for(*locale);
    let mut result = Vec::new();
    while !fallback.get().is_unknown() {
        result.push(fallback.get().to_string());
        fallback.step();
    }
    result
}
impl Notation {
    pub fn new(
        locale: &DataLocale,
        system: &str,
        options: &NumberFormatOptions,
        prepared: &Prepared,
    ) -> anyhow::Result<Self> {
        match options.notation {
            NumberNotation::Standard => Ok(Self::Standard),
            NumberNotation::Scientific | NumberNotation::Engineering => {
                let index = ancestry(locale)
                    .into_iter()
                    .find_map(|tag| {
                        data::EXPONENT_LOCALES
                            .binary_search_by_key(&tag.as_str(), |(name, _)| *name)
                            .ok()
                    })
                    .ok_or_else(|| anyhow::anyhow!("Missing exponent symbols for {locale}"))?;
                let system_index = data::SYSTEMS
                    .binary_search(&system)
                    .expect("accepted numeric system");
                let policy = data::EXPONENT_LOCALES[index].1;
                let digits = super::data::DIGITS
                    .binary_search_by_key(&system, |(name, _)| *name)
                    .expect("accepted numeric digits");
                Ok(Self::Exponent {
                    engineering: options.notation == NumberNotation::Engineering,
                    separator: data::EXPONENT_SYMBOLS[data::EXPONENT_SETS[policy][system_index]],
                    minus: prepared.minus_sign.clone(),
                    digits: super::data::DIGITS[digits].1,
                })
            }
            NumberNotation::Compact => Ok(Self::Compact(compact::Compact::new(
                locale, system, options, prepared,
            )?)),
        }
    }
    fn exponent(&self, magnitude: i16) -> i16 {
        match self {
            Self::Standard => 0,
            Self::Exponent {
                engineering: true, ..
            } => magnitude.div_euclid(3) * 3,
            Self::Exponent { .. } => magnitude,
            Self::Compact(data) => data.exponent(magnitude),
        }
    }
    pub fn round(&self, number: Decimal, precision: &Precision) -> Rounded {
        if matches!(self, Self::Standard) {
            let mut number = precision.round(number);
            number.sign = Sign::None;
            return Rounded {
                number,
                exponent: 0,
            };
        }
        let magnitude = number.absolute.nonzero_magnitude_start();
        let mut exponent = if number.absolute.is_zero() {
            0
        } else {
            self.exponent(magnitude)
        };
        let scale = |exponent: i16| {
            let mut value = number.clone();
            value.multiply_pow10(-exponent);
            precision.round(value)
        };
        let mut rounded = scale(exponent);
        if !rounded.absolute.is_zero()
            && rounded.absolute.nonzero_magnitude_start() != magnitude - exponent
        {
            let promoted = self.exponent(magnitude + 1);
            if promoted != exponent {
                exponent = promoted;
                rounded = scale(exponent);
            }
        }
        rounded.sign = Sign::None;
        Rounded {
            number: rounded,
            exponent,
        }
    }
    pub fn operands(&self, rounded: &Rounded) -> PluralOperands {
        super::plurals::scaled_operands(
            &rounded.number,
            rounded.exponent,
            if matches!(self, Self::Compact(_)) {
                rounded.exponent as usize
            } else {
                0
            },
        )
    }
    pub fn render(
        &self,
        number: String,
        rounded: Option<&Rounded>,
        negative: bool,
        sign: Sign,
        prepared: &Prepared,
    ) -> Rendered {
        let Some(rounded) = rounded else {
            return Rendered {
                text: number,
                sign,
                currency: false,
            };
        };
        match self {
            Self::Standard => Rendered {
                text: number,
                sign,
                currency: false,
            },
            Self::Exponent {
                separator,
                minus,
                digits,
                ..
            } => {
                let exponent = rounded
                    .exponent
                    .unsigned_abs()
                    .to_string()
                    .chars()
                    .map(|n| digits[n.to_digit(10).unwrap() as usize])
                    .collect::<String>();
                Rendered {
                    text: format!(
                        "{number}{separator}{}{exponent}",
                        if rounded.exponent < 0 {
                            minus.as_str()
                        } else {
                            ""
                        }
                    ),
                    sign,
                    currency: false,
                }
            }
            Self::Compact(data) => data.render(number, rounded, negative, sign, prepared),
        }
    }
}
