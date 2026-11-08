//! ECMA-402 digit resolution and rounding on exact shortest-decimal inputs.
use super::{
    NumberFormatOptions, NumberNotation, NumberRoundingMode as Mode,
    NumberRoundingPriority as Priority, NumberTrailingZeroDisplay,
};
use fixed_decimal::{Decimal, RoundingIncrement, SignedRoundingMode, UnsignedRoundingMode};

#[derive(Clone, Copy, Debug)]
enum Digits {
    Fraction {
        min: u8,
        max: u8,
    },
    Significant {
        min: u8,
        max: u8,
    },
    Both {
        fraction: (u8, u8),
        significant: (u8, u8),
        more: bool,
    },
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Precision {
    digits: Digits,
    minimum_integer: u8,
    increment: (RoundingIncrement, i16),
    mode: SignedRoundingMode,
    strip_integer: bool,
}
fn bound(value: u8, min: u8, max: u8, name: &str) -> anyhow::Result<u8> {
    anyhow::ensure!(
        (min..=max).contains(&value),
        "{name} must be in {min}..={max}"
    );
    Ok(value)
}
impl Precision {
    pub fn new(options: &NumberFormatOptions, defaults: (u8, u8)) -> anyhow::Result<Self> {
        let minimum_integer = bound(
            options.minimum_integer_digits,
            1,
            21,
            "minimumIntegerDigits",
        )?;
        let mut increment = options.rounding_increment;
        anyhow::ensure!(
            [
                1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000
            ]
            .contains(&increment),
            "Invalid roundingIncrement"
        );
        let mut shift = 0;
        while increment.is_multiple_of(10) {
            increment /= 10;
            shift += 1;
        }
        let increment = (
            match increment {
                1 => RoundingIncrement::MultiplesOf1,
                2 => RoundingIncrement::MultiplesOf2,
                5 => RoundingIncrement::MultiplesOf5,
                25 => RoundingIncrement::MultiplesOf25,
                _ => unreachable!("validated decimal rounding increment"),
            },
            shift,
        );
        let has_significant = options.minimum_significant_digits.is_some()
            || options.maximum_significant_digits.is_some();
        let compact_default = options.notation == NumberNotation::Compact
            && options.rounding_priority == Priority::Auto
            && !has_significant
            && options.minimum_fraction_digits.is_none()
            && options.maximum_fraction_digits.is_none();
        let need_fraction =
            !compact_default && (options.rounding_priority != Priority::Auto || !has_significant);
        let need_significant =
            !compact_default && (options.rounding_priority != Priority::Auto || has_significant);
        let fraction = if need_fraction {
            let minimum = options
                .minimum_fraction_digits
                .map(|v| bound(v, 0, 100, "minimumFractionDigits"))
                .transpose()?;
            let maximum = options
                .maximum_fraction_digits
                .map(|v| bound(v, 0, 100, "maximumFractionDigits"))
                .transpose()?;
            let default_max = if options.rounding_increment == 1 {
                defaults.1
            } else {
                defaults.0
            };
            let min = minimum.unwrap_or_else(|| defaults.0.min(maximum.unwrap_or(100)));
            let max = maximum.unwrap_or_else(|| default_max.max(min));
            anyhow::ensure!(
                min <= max,
                "minimumFractionDigits exceeds maximumFractionDigits"
            );
            (min, max)
        } else {
            (0, 0)
        };
        let significant = if need_significant {
            let min = bound(
                options.minimum_significant_digits.unwrap_or(1),
                1,
                21,
                "minimumSignificantDigits",
            )?;
            let max = bound(
                options.maximum_significant_digits.unwrap_or(21),
                min,
                21,
                "maximumSignificantDigits",
            )?;
            (min, max)
        } else {
            (1, 21)
        };
        let digits = if compact_default {
            Digits::Both {
                fraction: (0, 0),
                significant: (1, 2),
                more: true,
            }
        } else {
            match options.rounding_priority {
                Priority::MorePrecision | Priority::LessPrecision => Digits::Both {
                    fraction,
                    significant,
                    more: options.rounding_priority == Priority::MorePrecision,
                },
                Priority::Auto if has_significant => Digits::Significant {
                    min: significant.0,
                    max: significant.1,
                },
                Priority::Auto => Digits::Fraction {
                    min: fraction.0,
                    max: fraction.1,
                },
            }
        };
        if options.rounding_increment != 1 {
            anyhow::ensure!(
                matches!(digits, Digits::Fraction { .. }),
                "roundingIncrement requires fraction precision"
            );
            anyhow::ensure!(
                fraction.0 == fraction.1,
                "roundingIncrement requires equal fraction bounds"
            );
        }
        let mode = match options.rounding_mode {
            Mode::Ceil => SignedRoundingMode::Ceil,
            Mode::Floor => SignedRoundingMode::Floor,
            Mode::HalfCeil => SignedRoundingMode::HalfCeil,
            Mode::HalfFloor => SignedRoundingMode::HalfFloor,
            Mode::Expand => SignedRoundingMode::Unsigned(UnsignedRoundingMode::Expand),
            Mode::Trunc => SignedRoundingMode::Unsigned(UnsignedRoundingMode::Trunc),
            Mode::HalfExpand => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand),
            Mode::HalfTrunc => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfTrunc),
            Mode::HalfEven => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfEven),
        };
        Ok(Self {
            digits,
            minimum_integer,
            increment,
            mode,
            strip_integer: options.trailing_zero_display
                == NumberTrailingZeroDisplay::StripIfInteger,
        })
    }
    fn fraction(&self, mut number: Decimal, min: u8, max: u8) -> (Decimal, i16) {
        let magnitude = -i16::from(max);
        number.round_with_mode_and_increment(
            magnitude + self.increment.1,
            self.mode,
            self.increment.0,
        );
        number.absolute.trim_end();
        number.absolute.pad_end(-i16::from(min));
        (number, magnitude)
    }
    fn significant(&self, mut number: Decimal, min: u8, max: u8) -> (Decimal, i16) {
        let magnitude = number.absolute.nonzero_magnitude_start() - i16::from(max) + 1;
        number.round_with_mode(magnitude, self.mode);
        let exponent = number.absolute.nonzero_magnitude_start();
        number.absolute.trim_end();
        number.absolute.pad_end(exponent - i16::from(min) + 1);
        (number, exponent - i16::from(max) + 1)
    }
    pub fn round(&self, number: Decimal) -> Decimal {
        let mut number = match self.digits {
            Digits::Fraction { min, max } => self.fraction(number, min, max).0,
            Digits::Significant { min, max } => self.significant(number, min, max).0,
            Digits::Both {
                fraction,
                significant,
                more,
            } => {
                let fixed = self.fraction(number.clone(), fraction.0, fraction.1);
                let significant = self.significant(number, significant.0, significant.1);
                if (fixed.1 < significant.1) == more {
                    fixed.0
                } else {
                    significant.0
                }
            }
        };
        // Percent scaling and rounding change visible bounds. Integer padding is only the
        // authored minimum; arithmetic must never create accidental leading zeroes.
        number.absolute.trim_start();
        if self.strip_integer && number.absolute.nonzero_magnitude_end() >= 0 {
            number.absolute.pad_end(0);
        }
        number.absolute.pad_start(i16::from(self.minimum_integer));
        number
    }
}
