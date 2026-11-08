//! One small official cardinal-rules provider shared by unit and currency names.
use icu_locale_core::DataLocale;
use icu_plurals::PluralRules;
use icu_provider::prelude::*;
use icu_provider_adapters::fallback::LocaleFallbackProvider;
use icu_provider_blob::BlobDataProvider;
use std::rc::Rc;

pub(super) fn cardinal(locale: &DataLocale) -> Result<PluralRules, DataError> {
    thread_local! {
        static DATA: Rc<LocaleFallbackProvider<BlobDataProvider>> = Rc::new(
            LocaleFallbackProvider::new(
                BlobDataProvider::try_new_from_static_blob(include_bytes!("../../assets/number-plural.postcard"))
                    .expect("hash-verified official cardinal plural data"),
                icu_locale_fallback::LocaleFallbacker::new().static_to_owned(),
            )
        );
    }
    DATA.with(|data| {
        PluralRules::try_new_cardinal_unstable(
            &data.as_ref().as_deserializing(),
            locale.into_locale().into(),
        )
    })
}

// Converted centrally so every localized name observes the same visible operands.
pub(super) fn operands(number: &fixed_decimal::Decimal) -> icu_plurals::PluralOperands {
    scaled_operands(number, 0, 0)
}
pub(super) fn scaled_operands(
    number: &fixed_decimal::Decimal,
    scale: i16,
    compact_exponent: usize,
) -> icu_plurals::PluralOperands {
    use icu_plurals::RawPluralOperands;
    // ICU's default Decimal conversion clips the first 18 fractional digits, which can
    // turn a tiny nonzero fraction into zero. Retain all visible lengths and the last
    // 18 digits, with a magnitude sentinel. Every pinned CLDR comparison is <= 1e6;
    // its modulo divisors divide 10^18. This preserves all rule results without a fork.
    const LIMIT: u64 = 1_000_000_000_000_000_000;
    #[derive(Default)]
    struct Digits {
        low: u64,
        large: bool,
    }
    impl Digits {
        fn push(&mut self, digit: u8) {
            let next = self.low * 10 + u64::from(digit);
            self.large |= next >= LIMIT;
            self.low = next % LIMIT;
        }
        fn value(&self) -> u64 {
            self.low + if self.large { LIMIT } else { 0 }
        }
    }
    let range = number.absolute.magnitude_range();
    let mut integer = Digits::default();
    for magnitude in (0..=(*range.end() + scale).max(0)).rev() {
        integer.push(number.absolute.digit_at(magnitude - scale));
    }
    let lower = (*range.start() + scale).min(0);
    let mut fraction = Digits::default();
    let mut t = 0;
    let mut w = 0;
    for magnitude in (lower..=-1).rev() {
        let digit = number.absolute.digit_at(magnitude - scale);
        fraction.push(digit);
        if digit != 0 {
            t = fraction.value();
            w = (-magnitude) as usize;
        }
    }
    RawPluralOperands {
        i: integer.value(),
        v: (-lower) as usize,
        w,
        f: fraction.value(),
        t,
        c: compact_exponent,
    }
    .into()
}
#[cfg(test)]
mod tests {
    use super::*;
    use icu_plurals::{PluralCategory, RawPluralOperands};
    #[test]
    fn tiny_nonzero_fractions_keep_their_visible_plural_operands() {
        let number: fixed_decimal::Decimal =
            ("0.".to_owned() + &"0".repeat(323) + "5").parse().unwrap();
        let raw = RawPluralOperands::from(operands(&number));
        assert_eq!((raw.i, raw.v, raw.w, raw.f, raw.t), (0, 324, 324, 5, 5));
        assert_eq!(
            cardinal(&"ar".parse().unwrap())
                .unwrap()
                .category_for(operands(&number)),
            PluralCategory::Other
        );
    }
    #[test]
    fn long_visible_zeros_and_low_fraction_moduli_are_not_clipped() {
        let n: fixed_decimal::Decimal = "1.00000000000000000000".parse().unwrap();
        let raw = RawPluralOperands::from(operands(&n));
        assert_eq!((raw.i, raw.v, raw.w, raw.f, raw.t), (1, 20, 0, 0, 0));
        let n: fixed_decimal::Decimal = "0.123456789012345678901".parse().unwrap();
        let raw = RawPluralOperands::from(operands(&n));
        assert_eq!(
            (raw.v, raw.w, raw.f % 1000, raw.t % 1000),
            (21, 21, 901, 901)
        );
        assert!(raw.f > 1_000_000);
    }
}
