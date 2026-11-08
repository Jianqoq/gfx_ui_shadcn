//! Grouping belongs to the selected numeric pattern, including explicit digit-system overrides.
use icu_locale_core::DataLocale;
mod data;
pub(super) fn sizes(locale: &DataLocale, system: &str) -> Option<(u8, u8)> {
    let fallbacker = icu_locale_fallback::LocaleFallbacker::new().for_config(Default::default());
    let mut fallback = fallbacker.fallback_for(*locale);
    while !fallback.get().is_unknown() {
        let locale = fallback.get().to_string();
        for system in [system, ""] {
            if let Ok(index) = data::GROUPS
                .binary_search_by_key(&(locale.as_str(), system), |(locale, system, _, _)| {
                    (*locale, *system)
                })
            {
                let (_, _, primary, secondary) = data::GROUPS[index];
                return Some((primary, secondary));
            }
        }
        fallback.step();
    }
    None
}
