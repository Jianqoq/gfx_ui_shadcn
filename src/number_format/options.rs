//! Typed native number options. Alternate notation options remain a separate source gate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberStyle {
    #[default]
    Decimal,
    Percent,
    Currency,
    Unit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberCurrencyDisplay {
    #[default]
    Symbol,
    NarrowSymbol,
    Code,
    Name,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberCurrencySign {
    #[default]
    Standard,
    Accounting,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberUnitDisplay {
    #[default]
    Short,
    Narrow,
    Long,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberGrouping {
    #[default]
    Auto,
    Always,
    Never,
    Min2,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberSignDisplay {
    #[default]
    Auto,
    Always,
    Never,
    ExceptZero,
    Negative,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberRoundingMode {
    Ceil,
    Floor,
    Expand,
    Trunc,
    HalfCeil,
    HalfFloor,
    #[default]
    HalfExpand,
    HalfTrunc,
    HalfEven,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberRoundingPriority {
    #[default]
    Auto,
    MorePrecision,
    LessPrecision,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberTrailingZeroDisplay {
    #[default]
    Auto,
    StripIfInteger,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberFormatOptions {
    pub style: NumberStyle,
    pub currency: Option<String>,
    pub currency_display: NumberCurrencyDisplay,
    pub currency_sign: NumberCurrencySign,
    pub unit: Option<String>,
    pub unit_display: NumberUnitDisplay,
    pub numbering_system: Option<String>,
    pub use_grouping: NumberGrouping,
    pub sign_display: NumberSignDisplay,
    pub minimum_integer_digits: u8,
    pub minimum_fraction_digits: Option<u8>,
    pub maximum_fraction_digits: Option<u8>,
    pub minimum_significant_digits: Option<u8>,
    pub maximum_significant_digits: Option<u8>,
    pub rounding_increment: u16,
    pub rounding_mode: NumberRoundingMode,
    pub rounding_priority: NumberRoundingPriority,
    pub trailing_zero_display: NumberTrailingZeroDisplay,
}
impl Default for NumberFormatOptions {
    fn default() -> Self {
        Self {
            style: NumberStyle::Decimal,
            currency: None,
            currency_display: NumberCurrencyDisplay::Symbol,
            currency_sign: NumberCurrencySign::Standard,
            unit: None,
            unit_display: NumberUnitDisplay::Short,
            numbering_system: None,
            use_grouping: NumberGrouping::Auto,
            sign_display: NumberSignDisplay::Auto,
            minimum_integer_digits: 1,
            minimum_fraction_digits: None,
            maximum_fraction_digits: None,
            minimum_significant_digits: None,
            maximum_significant_digits: None,
            rounding_increment: 1,
            rounding_mode: NumberRoundingMode::HalfExpand,
            rounding_priority: NumberRoundingPriority::Auto,
            trailing_zero_display: NumberTrailingZeroDisplay::Auto,
        }
    }
}
