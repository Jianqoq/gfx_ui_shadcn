//! Shared native number formatting. Raw control values never pass through formatted text.
use fixed_decimal::{Decimal, Sign};
mod currency;
mod data;
mod format;
mod grouping;
mod locale;
mod locale_data;
mod notation;
mod options;
mod percent;
mod percent_data;
mod plurals;
mod precision;
mod symbols;
mod unit;
pub(crate) use format::NumberFormatter;
pub use locale::NumberLocale;
pub use options::*;
pub(crate) use percent::DefaultPercentFormatter;

/// Exact shortest ECMAScript decimal input. All finite f64 spellings fit fixed_decimal's limits.
fn decimal(value: f64) -> Decimal {
    debug_assert!(value.is_finite());
    let mut buffer = ryu_js::Buffer::new();
    let text = buffer.format_finite(value.abs());
    // Positive JS exponents contain '+', which Decimal's coefficient parser rejects.
    let (coefficient, exponent) = text
        .split_once('e')
        .map_or((text, None), |(n, e)| (n, Some(e)));
    let mut result: Decimal = coefficient.parse().expect("finite ECMAScript coefficient");
    if let Some(exponent) = exponent {
        result.multiply_pow10(
            exponent
                .parse()
                .expect("finite f64 decimal exponent fits i16"),
        );
    }
    result.sign = if value.is_sign_negative() {
        Sign::Negative
    } else {
        Sign::None
    };
    result
}
/// Intl's default decimal policy, shared by range descriptions without format options.
#[derive(Debug)]
pub(crate) struct DefaultDecimalFormatter(NumberFormatter);
impl DefaultDecimalFormatter {
    pub fn new(locale: &NumberLocale) -> anyhow::Result<Self> {
        Ok(Self(NumberFormatter::new(
            locale,
            &NumberFormatOptions::default(),
        )?))
    }
    pub fn format(&self, value: f64) -> anyhow::Result<String> {
        anyhow::ensure!(value.is_finite(), "Formatted control values must be finite");
        Ok(self.0.format(value))
    }
}
#[cfg(test)]
mod tests;
