//! Prepared numeric formatting shared by controls; notation never changes the raw reading.
use super::{
    NumberFormatOptions, NumberGrouping, NumberLocale, NumberNotation, NumberSignDisplay,
    NumberStyle, data::DIGITS, decimal, notation::Notation, percent::NumberProvider,
    precision::Precision,
};
use fixed_decimal::Sign;
use icu_decimal::{DecimalFormatter, options::GroupingStrategy};
use icu_locale_core::{DataLocale, extensions::unicode::key};
#[cfg(test)]
mod notation_tests;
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
    notation: Notation,
}
fn sign(mode: NumberSignDisplay, negative: bool, zero: bool) -> Sign {
    match mode {
        NumberSignDisplay::Never => Sign::None,
        NumberSignDisplay::ExceptZero | NumberSignDisplay::Negative if zero => Sign::None,
        _ if negative => Sign::Negative,
        NumberSignDisplay::Always | NumberSignDisplay::ExceptZero => Sign::Positive,
        _ => Sign::None,
    }
}
impl NumberFormatter {
    pub fn new(locale: &NumberLocale, options: &NumberFormatOptions) -> anyhow::Result<Self> {
        let mut locale = locale.resolve(options.locale_matcher)?;
        if let Some(system) = options.numbering_system.as_deref() {
            anyhow::ensure!(
                system.split('-').all(|part| (3..=8).contains(&part.len())
                    && part.bytes().all(|b| b.is_ascii_alphanumeric())),
                "Invalid numberingSystem"
            );
            // Unknown well-formed options retain a supported locale extension.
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
        let data_locale = DataLocale::from(&locale);
        let currency = super::currency::Spec::resolve(options)?;
        let unit = super::unit::Spec::resolve(options)?
            .map(|s| super::unit::Unit::new(s, &data_locale))
            .transpose()?;
        // Omitted grouping is notation-dependent; explicit Auto remains locale Auto.
        let grouping = match options.use_grouping {
            NumberGrouping::Default if options.notation == NumberNotation::Compact => {
                NumberGrouping::Min2
            }
            NumberGrouping::Default => NumberGrouping::Auto,
            selected => selected,
        };
        let provider = NumberProvider::new(options.style, grouping, currency);
        let strategy = match grouping {
            NumberGrouping::Default => unreachable!("grouping default resolved above"),
            NumberGrouping::Auto | NumberGrouping::Always => GroupingStrategy::Auto,
            NumberGrouping::Never => GroupingStrategy::Never,
            NumberGrouping::Min2 => GroupingStrategy::Min2,
        };
        let inner = DecimalFormatter::try_new_unstable(&provider, locale.into(), strategy.into())?;
        let prepared = provider.finish()?;
        let defaults = match options.style {
            NumberStyle::Percent => (0, 0),
            NumberStyle::Currency if options.notation == NumberNotation::Standard => {
                let digits = prepared
                    .currency
                    .as_ref()
                    .expect("prepared currency style")
                    .digits;
                (digits, digits)
            }
            _ => (0, 3),
        };
        let precision = Precision::new(options, defaults)?;
        let notation = Notation::new(&data_locale, &prepared.system, options, &prepared)?;
        Ok(Self {
            inner,
            prepared,
            precision,
            style: options.style,
            sign: options.sign_display,
            unit,
            notation,
        })
    }
    pub fn format(&self, value: f64) -> String {
        let rounded = value.is_finite().then(|| {
            let mut number = decimal(value);
            if self.style == NumberStyle::Percent {
                number.multiply_pow10(2);
            }
            self.notation.round(number, &self.precision)
        });
        let zero = rounded
            .as_ref()
            .map_or(value.is_nan(), |n| n.number.absolute.is_zero());
        let number = rounded.as_ref().map_or_else(
            || {
                if value.is_nan() {
                    self.prepared.nan.to_owned()
                } else {
                    self.prepared.infinity.to_owned()
                }
            },
            |n| self.inner.format_to_string(&n.number),
        );
        let negative = value.is_sign_negative() && !value.is_nan();
        let sign = sign(self.sign, negative, zero);
        let rendered =
            self.notation
                .render(number, rounded.as_ref(), negative, sign, &self.prepared);
        let operands = if self.unit.is_some()
            || self
                .prepared
                .currency
                .as_ref()
                .is_some_and(|currency| currency.needs_operands())
        {
            rounded.as_ref().map(|n| self.notation.operands(n))
        } else {
            None
        };
        if let Some(unit) = &self.unit {
            return unit.format(
                &self.prepared.decorate(&rendered.text, rendered.sign),
                operands,
            );
        }
        if !rendered.currency
            && let Some(currency) = &self.prepared.currency
        {
            return currency.format(&rendered.text, operands, rendered.sign, &self.prepared);
        }
        self.prepared.decorate(&rendered.text, rendered.sign)
    }
}
