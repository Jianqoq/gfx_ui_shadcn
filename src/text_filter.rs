//! The pinned Base filter compares fixed UTF-16 windows, not normalized UTF-8 substrings.
use icu_collator::{
    Collator, CollatorPreferences,
    options::{AlternateHandling, CollatorOptions, MaxVariable, Strength},
    preferences::CollationType,
};
use icu_locale_core::Locale;
use icu_provider_adapters::fallback::LocaleFallbackProvider;
use icu_provider_blob::BlobDataProvider;
use std::{cmp::Ordering, rc::Rc};
#[derive(Clone)]
pub struct StringFilter(Rc<Collator>);
impl StringFilter {
    pub fn new(locale: Option<&str>) -> anyhow::Result<Self> {
        let locale = locale
            .map(str::to_owned)
            .or_else(sys_locale::get_locale)
            .unwrap_or_else(|| "und".into());
        let locale: Locale = locale.parse()?;
        let mut preferences: CollatorPreferences = locale.into();
        preferences.collation_type = Some(CollationType::Search);
        let mut options = CollatorOptions::default();
        options.strength = Some(Strength::Primary);
        options.alternate_handling = Some(AlternateHandling::Shifted);
        options.max_variable = Some(MaxVariable::Punctuation);
        let blob = BlobDataProvider::try_new_from_static_blob(include_bytes!(
            "../assets/combobox-collation.postcard"
        ))?;
        let provider = LocaleFallbackProvider::new(
            blob,
            icu_locale_fallback::LocaleFallbacker::new().static_to_owned(),
        );
        Ok(Self(Rc::new(Collator::try_new_with_buffer_provider(
            &provider,
            preferences,
            options,
        )?)))
    }
    pub fn prepare(&self, query: &str) -> FilterQuery<'_> {
        FilterQuery {
            collator: &self.0,
            query: query.encode_utf16().collect(),
        }
    }
    pub fn contains(&self, label: &str, query: &str) -> bool {
        self.prepare(query).contains(label)
    }
}
pub struct FilterQuery<'a> {
    collator: &'a Collator,
    query: Vec<u16>,
}
impl FilterQuery<'_> {
    fn equal(&self, value: &[u16]) -> bool {
        // A fixed JavaScript UTF-16 slice may cut a surrogate pair. ICU4X replaces that
        // unpaired unit with U+FFFD; Intl keeps its distinct collation weight. Every
        // input string here is valid Unicode, so only the slice boundaries can break.
        if value.first().is_some_and(|u| (0xdc00..=0xdfff).contains(u))
            || value.last().is_some_and(|u| (0xd800..=0xdbff).contains(u))
        {
            return false;
        }
        self.collator
            .as_borrowed()
            .compare_utf16(value, &self.query)
            == Ordering::Equal
    }
    pub fn contains(&self, label: &str) -> bool {
        if self.query.is_empty() {
            return true;
        }
        let label: Vec<_> = label.encode_utf16().collect();
        label
            .windows(self.query.len())
            .any(|window| self.equal(window))
    }
    pub fn starts_with(&self, label: &str) -> bool {
        if self.query.is_empty() {
            return true;
        }
        let label: Vec<_> = label.encode_utf16().collect();
        self.equal(&label[..self.query.len().min(label.len())])
    }
    pub fn ends_with(&self, label: &str) -> bool {
        if self.query.is_empty() {
            return true;
        }
        let label: Vec<_> = label.encode_utf16().collect();
        label.len() >= self.query.len() && self.equal(&label[label.len() - self.query.len()..])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_search_matches_every_recorded_browser_locale_and_fixed_utf16_window() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/combobox-filter-cases.json"))
                .unwrap();
        let oracle: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/combobox-browser.json")).unwrap();
        let labels = cases["labels"].as_array().unwrap();
        let queries = cases["queries"].as_array().unwrap();
        assert_eq!(
            oracle["filtering"].as_array().unwrap().len(),
            cases["locales"].as_array().unwrap().len()
        );
        for locale in oracle["filtering"].as_array().unwrap() {
            let name = locale["locale"].as_str().unwrap();
            let filter = StringFilter::new(Some(name)).unwrap();
            for (i, label) in labels.iter().enumerate() {
                for (j, query) in queries.iter().enumerate() {
                    let (label, query) = (label.as_str().unwrap(), query.as_str().unwrap());
                    let prepared = filter.prepare(query);
                    assert_eq!(
                        serde_json::json!([
                            prepared.contains(label),
                            prepared.starts_with(label),
                            prepared.ends_with(label)
                        ]),
                        locale["values"][i][j],
                        "locale={name} label={label:?} query={query:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn malformed_locale_is_an_error_and_empty_query_still_matches_empty_text() {
        assert!(StringFilter::new(Some("bad_locale_!")).is_err());
        let filter = StringFilter::new(Some("en-US")).unwrap();
        assert!(filter.contains("", ""));
        assert!(!filter.contains("", "x"));
        assert!(
            !filter.contains("Straße", "strasse"),
            "source windows do not expand character counts"
        );
    }
}
