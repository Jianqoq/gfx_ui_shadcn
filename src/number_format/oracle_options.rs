//! Development-only oracle conversion, shared by numeric tests and native acceptance scenes.
use super::*;
pub fn options(value: &serde_json::Value) -> NumberFormatOptions {
    let mut result = NumberFormatOptions::default();
    for (key, value) in value.as_object().unwrap() {
        match key.as_str() {
            "localeMatcher" => {
                result.locale_matcher = match value.as_str().unwrap() {
                    "lookup" => NumberLocaleMatcher::Lookup,
                    "best fit" => NumberLocaleMatcher::BestFit,
                    _ => panic!("locale matcher"),
                }
            }
            "style" => {
                result.style = match value.as_str().unwrap() {
                    "decimal" => NumberStyle::Decimal,
                    "percent" => NumberStyle::Percent,
                    "currency" => NumberStyle::Currency,
                    "unit" => NumberStyle::Unit,
                    _ => panic!("unimplemented style in oracle"),
                }
            }
            "notation" => {
                result.notation = match value.as_str().unwrap() {
                    "standard" => NumberNotation::Standard,
                    "scientific" => NumberNotation::Scientific,
                    "engineering" => NumberNotation::Engineering,
                    "compact" => NumberNotation::Compact,
                    _ => panic!("notation"),
                }
            }
            "compactDisplay" => {
                result.compact_display = match value.as_str().unwrap() {
                    "short" => NumberCompactDisplay::Short,
                    "long" => NumberCompactDisplay::Long,
                    _ => panic!("compact display"),
                }
            }
            "currency" => result.currency = Some(value.as_str().unwrap().into()),
            "unit" => result.unit = Some(value.as_str().unwrap().into()),
            "unitDisplay" => {
                result.unit_display = match value.as_str().unwrap() {
                    "short" => NumberUnitDisplay::Short,
                    "narrow" => NumberUnitDisplay::Narrow,
                    "long" => NumberUnitDisplay::Long,
                    _ => panic!("unit display"),
                }
            }
            "currencyDisplay" => {
                result.currency_display = match value.as_str().unwrap() {
                    "symbol" => NumberCurrencyDisplay::Symbol,
                    "narrowSymbol" => NumberCurrencyDisplay::NarrowSymbol,
                    "code" => NumberCurrencyDisplay::Code,
                    "name" => NumberCurrencyDisplay::Name,
                    _ => panic!("currency display"),
                }
            }
            "currencySign" => {
                result.currency_sign = match value.as_str().unwrap() {
                    "standard" => NumberCurrencySign::Standard,
                    "accounting" => NumberCurrencySign::Accounting,
                    _ => panic!("currency sign"),
                }
            }
            "numberingSystem" => result.numbering_system = Some(value.as_str().unwrap().into()),
            "useGrouping" => {
                result.use_grouping = if value == false {
                    NumberGrouping::Never
                } else {
                    match value.as_str().unwrap() {
                        "auto" => NumberGrouping::Auto,
                        "always" => NumberGrouping::Always,
                        "min2" => NumberGrouping::Min2,
                        _ => panic!("grouping"),
                    }
                }
            }
            "signDisplay" => {
                result.sign_display = match value.as_str().unwrap() {
                    "auto" => NumberSignDisplay::Auto,
                    "always" => NumberSignDisplay::Always,
                    "never" => NumberSignDisplay::Never,
                    "exceptZero" => NumberSignDisplay::ExceptZero,
                    "negative" => NumberSignDisplay::Negative,
                    _ => panic!("sign"),
                }
            }
            "minimumIntegerDigits" => {
                result.minimum_integer_digits = value.as_u64().unwrap().try_into().unwrap()
            }
            "minimumFractionDigits" => {
                result.minimum_fraction_digits = Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "maximumFractionDigits" => {
                result.maximum_fraction_digits = Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "minimumSignificantDigits" => {
                result.minimum_significant_digits =
                    Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "maximumSignificantDigits" => {
                result.maximum_significant_digits =
                    Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "roundingIncrement" => {
                result.rounding_increment = value.as_u64().unwrap().try_into().unwrap()
            }
            "roundingMode" => {
                result.rounding_mode = match value.as_str().unwrap() {
                    "ceil" => NumberRoundingMode::Ceil,
                    "floor" => NumberRoundingMode::Floor,
                    "expand" => NumberRoundingMode::Expand,
                    "trunc" => NumberRoundingMode::Trunc,
                    "halfCeil" => NumberRoundingMode::HalfCeil,
                    "halfFloor" => NumberRoundingMode::HalfFloor,
                    "halfExpand" => NumberRoundingMode::HalfExpand,
                    "halfTrunc" => NumberRoundingMode::HalfTrunc,
                    "halfEven" => NumberRoundingMode::HalfEven,
                    _ => panic!("rounding mode"),
                }
            }
            "roundingPriority" => {
                result.rounding_priority = match value.as_str().unwrap() {
                    "auto" => NumberRoundingPriority::Auto,
                    "morePrecision" => NumberRoundingPriority::MorePrecision,
                    "lessPrecision" => NumberRoundingPriority::LessPrecision,
                    _ => panic!("priority"),
                }
            }
            "trailingZeroDisplay" => {
                result.trailing_zero_display = match value.as_str().unwrap() {
                    "auto" => NumberTrailingZeroDisplay::Auto,
                    "stripIfInteger" => NumberTrailingZeroDisplay::StripIfInteger,
                    _ => panic!("trailing"),
                }
            }
            _ => panic!("unknown source option {key}"),
        }
    }
    result
}
