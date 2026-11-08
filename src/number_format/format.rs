//! Prepared standard numeric formatting shared by control defaults and explicit options.
use super::{
    NumberFormatOptions, NumberGrouping, NumberLocale, NumberSignDisplay, NumberStyle,
    data::DIGITS, decimal, percent::NumberProvider, precision::Precision,
};
use fixed_decimal::Sign;
use icu_decimal::{DecimalFormatter, options::GroupingStrategy};
use icu_locale_core::extensions::unicode::key;
#[cfg(test)]
mod tests;

#[derive(Debug)]
pub(crate) struct NumberFormatter {
    inner: DecimalFormatter,
    prepared: super::percent::Prepared,
    precision: Precision,
    style: NumberStyle,
    sign: NumberSignDisplay,
}
fn sign(mode: NumberSignDisplay, negative: bool, zero: bool) -> Sign {
    match mode {
        NumberSignDisplay::Never => Sign::None,
        NumberSignDisplay::ExceptZero if zero => Sign::None,
        NumberSignDisplay::Negative if zero => Sign::None,
        _ if negative => Sign::Negative,
        NumberSignDisplay::Always | NumberSignDisplay::ExceptZero => Sign::Positive,
        _ => Sign::None,
    }
}
impl NumberFormatter {
    pub fn new(locale: &NumberLocale, options: &NumberFormatOptions) -> anyhow::Result<Self> {
        let mut locale = locale.resolve()?;
        if let Some(system) = options.numbering_system.as_deref() {
            anyhow::ensure!(
                system.split('-').all(|part| (3..=8).contains(&part.len())
                    && part.bytes().all(|v| v.is_ascii_alphanumeric())),
                "Invalid numberingSystem"
            );
            // ResolveLocale only accepts an exact available option. Unknown well-formed
            // options retain a supported locale extension; they do not overwrite it.
            if DIGITS
                .binary_search_by_key(&system, |(name, _)| *name)
                .is_ok()
            {
                locale
                    .extensions
                    .unicode
                    .keywords
                    .set(key!("nu"), system.parse()?);
            }
        }
        let precision = Precision::new(options)?;
        let provider = NumberProvider::new(options.style, options.use_grouping);
        let grouping = match options.use_grouping {
            NumberGrouping::Auto | NumberGrouping::Always => GroupingStrategy::Auto,
            NumberGrouping::Never => GroupingStrategy::Never,
            NumberGrouping::Min2 => GroupingStrategy::Min2,
        };
        let inner = DecimalFormatter::try_new_unstable(&provider, locale.into(), grouping.into())?;
        let prepared = provider.finish()?;
        Ok(Self {
            inner,
            prepared,
            precision,
            style: options.style,
            sign: options.sign_display,
        })
    }
    pub fn format(&self, value: f64) -> String {
        let (number, zero) = if value.is_nan() {
            (self.prepared.nan.to_owned(), true)
        } else if value.is_infinite() {
            (self.prepared.infinity.to_owned(), false)
        } else {
            let mut number = decimal(value);
            if self.style == NumberStyle::Percent {
                number.multiply_pow10(2);
            }
            let mut number = self.precision.round(number);
            let zero = number.absolute.is_zero();
            number.sign = Sign::None;
            (self.inner.format_to_string(&number), zero)
        };
        // NaN is unsigned; ExceptZero also leaves it unsigned. Always still emits +NaN.
        let sign = sign(self.sign, value.is_sign_negative() && !value.is_nan(), zero);
        self.prepared.decorate(&number, sign)
    }
}
