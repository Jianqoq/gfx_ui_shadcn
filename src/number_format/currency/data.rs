//! Shared official currency data and complete resolved-locale identity/override lookup.
use super::{CurrencyType, Display, Spec, locale_data};
use icu_locale_core::DataLocale;
use icu_provider_adapters::fallback::LocaleFallbackProvider;
use icu_provider_blob::BlobDataProvider;
use std::rc::Rc;
fn locale_index(locale: &DataLocale) -> Option<usize> {
    let fallbacker = icu_locale_fallback::LocaleFallbacker::new().for_config(Default::default());
    let mut fallback = fallbacker.fallback_for(*locale);
    while !fallback.get().is_unknown() {
        if let Ok(index) = locale_data::LOCALES
            .binary_search_by_key(&fallback.get().to_string().as_str(), |(locale, _)| *locale)
        {
            return Some(index);
        }
        fallback.step();
    }
    None
}
pub(super) fn uses_code(locale: &DataLocale, code: CurrencyType, display: Display) -> bool {
    let code = code.iso_code();
    let Ok(code) = locale_data::CODES.binary_search(&code.as_str()) else {
        return true;
    };
    let Some(locale) = locale_index(locale) else {
        return true;
    };
    let display = match display {
        Display::Symbol => 0,
        Display::NarrowSymbol => 1,
        Display::Name => 2,
        Display::Code => return true,
    };
    let policy = &locale_data::POLICIES[locale_data::LOCALES[locale].1];
    policy[display][code / 64] & (1 << (code % 64)) != 0
}

pub(super) type Provider = LocaleFallbackProvider<BlobDataProvider>;
pub(super) fn provider() -> Rc<Provider> {
    thread_local! {
        static DATA: Rc<Provider> = Rc::new(LocaleFallbackProvider::new(
            BlobDataProvider::try_new_from_static_blob(include_bytes!("../../../assets/number-currency.postcard"))
                .expect("hash-verified official currency data"),
            icu_locale_fallback::LocaleFallbacker::new().static_to_owned(),
        ));
    }
    DATA.with(Rc::clone)
}

pub(super) fn separators(
    spec: &Spec,
    locale: &DataLocale,
) -> Option<(Option<&'static str>, Option<&'static str>)> {
    let locale = locale_data::LOCALES[locale_index(locale)?].0;
    let code = spec.code.iso_code();
    let index = locale_data::OVERRIDES
        .binary_search_by_key(&(locale, code.as_str()), |(locale, code, _, _)| {
            (*locale, *code)
        })
        .ok()?;
    let (_, _, decimal, group) = locale_data::OVERRIDES[index];
    Some((decimal, group))
}

// Currency symbol/code patterns can group differently from ordinary decimal numbers.
// The name form uses the decimal pattern; applying symbol grouping to it would be incorrect.
pub(super) fn grouping(spec: &Spec, locale: &DataLocale, system: &str) -> Option<(u8, u8)> {
    if spec.display == Display::Name {
        return None;
    }
    let locale = locale_data::LOCALES[locale_index(locale)?].0;
    [system, ""].into_iter().find_map(|system| {
        let index = locale_data::GROUPS
            .binary_search_by_key(&(locale, system), |(locale, system, _, _)| {
                (*locale, *system)
            })
            .ok()?;
        let (_, _, primary, secondary) = locale_data::GROUPS[index];
        Some((primary, secondary))
    })
}
