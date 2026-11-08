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
#[cfg(test)]
mod unit_tests;

#[derive(Debug)]
pub(crate) struct NumberFormatter {
    inner: DecimalFormatter,
    prepared: super::percent::Prepared,
    precision: Precision,
    style: NumberStyle,
    sign: NumberSignDisplay,
    unit: Option<super::unit::Unit>,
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
        let currency = super::currency::Spec::resolve(options)?;
        let unit = super::unit::Spec::resolve(options)?
            .map(|spec| super::unit::Unit::new(spec, &icu_locale_core::DataLocale::from(&locale)))
            .transpose()?;
        let provider = NumberProvider::new(options.style, options.use_grouping, currency);
        let grouping = match options.use_grouping {
            NumberGrouping::Auto | NumberGrouping::Always => GroupingStrategy::Auto,
            NumberGrouping::Never => GroupingStrategy::Never,
            NumberGrouping::Min2 => GroupingStrategy::Min2,
        };
        let inner = DecimalFormatter::try_new_unstable(&provider, locale.into(), grouping.into())?;
        let prepared = provider.finish()?;
        let defaults = match options.style {
            NumberStyle::Decimal | NumberStyle::Unit => (0, 3),
            NumberStyle::Percent => (0, 0),
            NumberStyle::Currency => {
                let digits = prepared
                    .currency
                    .as_ref()
                    .expect("prepared currency style")
                    .digits;
                (digits, digits)
            }
        };
        let precision = Precision::new(options, defaults)?;
        Ok(Self {
            inner,
            prepared,
            precision,
            style: options.style,
            sign: options.sign_display,
            unit,
        })
    }
    pub fn format(&self, value: f64) -> String {
        let rounded = value.is_finite().then(|| {
            let mut number = decimal(value);
            if self.style == NumberStyle::Percent {
                number.multiply_pow10(2);
            }
            let mut number = self.precision.round(number);
            number.sign = Sign::None;
            number
        });
        let zero = rounded
            .as_ref()
            .map_or(value.is_nan(), |number| number.absolute.is_zero());
        let number = rounded.as_ref().map_or_else(
            || {
                if value.is_nan() {
                    self.prepared.nan.to_owned()
                } else {
                    self.prepared.infinity.to_owned()
                }
            },
            |number| self.inner.format_to_string(number),
        );
        // NaN is unsigned; ExceptZero also leaves it unsigned. Always still emits +NaN.
        let sign = sign(self.sign, value.is_sign_negative() && !value.is_nan(), zero);
        if let Some(unit) = &self.unit {
            return unit.format(&self.prepared.decorate(&number, sign), rounded.as_ref());
        }
        self.prepared.currency.as_ref().map_or_else(
            || self.prepared.decorate(&number, sign),
            |currency| currency.format(&number, rounded.as_ref(), sign, &self.prepared),
        )
    }
}
