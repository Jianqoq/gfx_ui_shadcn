//! Finite 18-digit arithmetic for the nested browser range value, not Slider proposals.
//! Adapted from Chromium Decimal (c) 2012 Google Inc., BSD-3-Clause.
//! See licenses/chromium-decimal.txt and docs/slider.md for source/projection scope.
use std::cmp::Ordering;
const MAX: u64 = 999_999_999_999_999_999;
#[derive(Clone, Copy, Debug)]
pub(super) struct Decimal {
    coefficient: u64,
    exponent: i32,
    negative: bool,
}
fn digits(n: u64) -> i32 {
    if n == 0 { 0 } else { n.ilog10() as i32 + 1 }
}
fn down(n: u64, places: i32) -> u64 {
    if places >= 19 {
        0
    } else {
        n / 10_u64.pow(places as u32)
    }
}
impl Decimal {
    fn new(mut coefficient: u128, mut exponent: i32, negative: bool) -> Self {
        while coefficient > u128::from(MAX) {
            coefficient /= 10;
            exponent += 1;
        }
        Self {
            coefficient: coefficient as u64,
            exponent,
            negative,
        }
    }
    pub fn number(value: f64) -> Self {
        Self::parse(ryu_js::Buffer::new().format(value))
    }
    pub fn parse(text: &str) -> Self {
        let (negative, text) = text.strip_prefix('-').map_or((false, text), |s| (true, s));
        let (mantissa, exponent) = text
            .split_once('e')
            .map_or((text, 0), |(s, e)| (s, e.parse::<i32>().unwrap()));
        let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let integer = integer.trim_start_matches('0');
        let mut coefficient = 0_u64;
        let mut count = 0;
        let mut extra = 0;
        for digit in integer.bytes() {
            if count < 18 {
                coefficient = coefficient * 10 + u64::from(digit - b'0');
                count += 1;
            } else {
                extra += 1;
            }
        }
        let mut fractional = 0;
        // Leading fractional zeroes consume the browser parser's precision budget too.
        for digit in fraction.bytes().take((18 - count) as usize) {
            coefficient = coefficient * 10 + u64::from(digit - b'0');
            fractional += 1;
        }
        Self::new(
            u128::from(coefficient),
            exponent + extra - fractional,
            negative,
        )
    }
    pub fn add(self, rhs: Self) -> Self {
        let mut exponent = self.exponent.min(rhs.exponent);
        let (mut a, mut b) = (self.coefficient, rhs.coefficient);
        if self.exponent > rhs.exponent && a != 0 {
            let delta = self.exponent - rhs.exponent;
            let overflow = (digits(a) + delta - 18).max(0);
            a *= 10_u64.pow((delta - overflow) as u32);
            b = down(b, overflow);
            exponent += overflow;
        } else if self.exponent < rhs.exponent && b != 0 {
            let delta = rhs.exponent - self.exponent;
            let overflow = (digits(b) + delta - 18).max(0);
            b *= 10_u64.pow((delta - overflow) as u32);
            a = down(a, overflow);
            exponent += overflow;
        }
        let a = if self.negative {
            -i128::from(a)
        } else {
            i128::from(a)
        };
        let b = if rhs.negative {
            -i128::from(b)
        } else {
            i128::from(b)
        };
        let sum = a + b;
        Self::new(sum.unsigned_abs(), exponent, sum < 0)
    }
    pub fn sub(self, mut rhs: Self) -> Self {
        rhs.negative = !rhs.negative;
        self.add(rhs)
    }
    pub fn mul(self, rhs: Self) -> Self {
        Self::new(
            u128::from(self.coefficient) * u128::from(rhs.coefficient),
            self.exponent + rhs.exponent,
            self.negative != rhs.negative,
        )
    }
    pub fn div(self, rhs: Self) -> Self {
        debug_assert_ne!(rhs.coefficient, 0);
        let mut exponent = self.exponent - rhs.exponent;
        let mut remainder = self.coefficient;
        let divisor = rhs.coefficient;
        let mut result = 0;
        if remainder != 0 {
            loop {
                while remainder < divisor && result < MAX / 10 {
                    remainder *= 10;
                    result *= 10;
                    exponent -= 1;
                }
                if remainder < divisor {
                    break;
                }
                let quotient = remainder / divisor;
                if result > MAX - quotient {
                    break;
                }
                result += quotient;
                remainder %= divisor;
                if remainder == 0 {
                    break;
                }
            }
            if remainder > divisor / 2 {
                result += 1;
            }
        }
        Self::new(u128::from(result), exponent, self.negative != rhs.negative)
    }
    pub fn round(self) -> Self {
        if self.exponent >= 0 {
            return self;
        }
        let places = -self.exponent;
        if digits(self.coefficient) < places {
            return Self::number(0.);
        }
        let mut result = down(self.coefficient, places - 1);
        if result % 10 >= 5 {
            result += 10;
        }
        Self::new(u128::from(result / 10), 0, self.negative)
    }
    pub fn abs(mut self) -> Self {
        self.negative = false;
        self
    }
    pub fn cmp(self, rhs: Self) -> Ordering {
        let difference = self.sub(rhs);
        if difference.coefficient == 0 {
            Ordering::Equal
        } else if difference.negative {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }
    pub fn serialize(self) -> String {
        if self.coefficient == 0 {
            return "0".into();
        }
        let mut exponent = self.exponent;
        let mut coefficient = self.coefficient;
        if exponent < 0 {
            let mut last = 0;
            while digits(coefficient) > 15 {
                last = coefficient % 10;
                coefficient /= 10;
                exponent += 1;
            }
            if last >= 5 {
                coefficient += 1;
            }
            while exponent < 0 && coefficient.is_multiple_of(10) {
                coefficient /= 10;
                exponent += 1;
            }
        }
        let digits = coefficient.to_string();
        let adjusted = exponent + digits.len() as i32 - 1;
        let mut result = if self.negative {
            "-".to_owned()
        } else {
            String::new()
        };
        if exponent <= 0 && adjusted >= -6 {
            if exponent == 0 {
                result.push_str(&digits);
            } else if adjusted >= 0 {
                let split = adjusted as usize + 1;
                result.push_str(&digits[..split]);
                result.push('.');
                result.push_str(&digits[split..]);
            } else {
                result.push_str("0.");
                result.extend(std::iter::repeat_n('0', (-adjusted - 1) as usize));
                result.push_str(&digits);
            }
        } else {
            let significant = digits.trim_end_matches('0');
            result.push_str(&significant[..1]);
            if significant.len() > 1 {
                result.push('.');
                result.push_str(&significant[1..]);
            }
            if adjusted != 0 {
                result.push_str(&format!("e{adjusted:+}"));
            }
        }
        result
    }
}
