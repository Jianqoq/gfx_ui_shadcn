//! Shared native decimal formatting. Raw control values never pass through formatted text.
use fixed_decimal::{Decimal, Sign, SignedRoundingMode, UnsignedRoundingMode};
use icu_decimal::DecimalFormatter;
mod data;
mod locale;
mod symbols;
pub use locale::NumberLocale;

/// The default Intl decimal policy, shared by range descriptions without format options.
/// Locale data is prepared once; formatting only processes a changed numeric value.
#[derive(Debug)]
pub(crate) struct DefaultDecimalFormatter {
    inner: DecimalFormatter,
}

impl DefaultDecimalFormatter {
    pub fn new(locale: &NumberLocale) -> anyhow::Result<Self> {
        Ok(Self {
            inner: DecimalFormatter::try_new_unstable(
                &symbols::SymbolsProvider,
                locale.resolve()?.into(),
                Default::default(),
            )?,
        })
    }

    pub fn format(&self, value: f64) -> anyhow::Result<String> {
        anyhow::ensure!(value.is_finite(), "Formatted control values must be finite");
        let mut buffer = ryu_js::Buffer::new();
        let text = buffer.format_finite(value.abs());
        // ECMAScript spells a positive exponent with '+', which fixed_decimal's parser
        // rejects. Parse the coefficient and apply its decimal exponent without binary scaling.
        let (coefficient, exponent) = text
            .split_once('e')
            .map_or((text, None), |(n, e)| (n, Some(e)));
        let mut decimal: Decimal = coefficient.parse()?;
        if let Some(exponent) = exponent {
            decimal.multiply_pow10(exponent.parse()?);
        }
        // Number.toString loses -0, whereas Intl keeps its sign. Preserve the numeric input.
        decimal.sign = if value.is_sign_negative() {
            Sign::Negative
        } else {
            Sign::None
        };
        // Intl's default is 0..3 fraction digits with halfExpand, not binary multiplication
        // followed by Rust's ties-to-even formatter.
        decimal.round_with_mode(
            -3,
            SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand),
        );
        decimal.absolute.trim_end();
        Ok(self.inner.format_to_string(&decimal))
    }
}

#[cfg(test)]
mod tests;
