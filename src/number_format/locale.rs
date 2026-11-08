use super::{NumberLocaleMatcher, data::AVAILABLE_LOCALES, locale_data::INHERITED_LOCALES};
use icu_locale::LocaleCanonicalizer;
use icu_locale_core::Locale;

/// Ordered BCP-47 language preferences. An empty list uses the native system locale.
/// Validation is deferred until a component actually needs formatted text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NumberLocale(Vec<String>);

impl NumberLocale {
    pub fn new(locales: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self(locales.into_iter().map(Into::into).collect())
    }
    pub fn locales(&self) -> &[String] {
        &self.0
    }

    pub(super) fn resolve(&self, matcher: NumberLocaleMatcher) -> anyhow::Result<Locale> {
        if let Some(locale) = self.matched(matcher)? {
            return Ok(locale);
        }
        // Only platform identifiers may use POSIX separators; authored tags remain strict.
        let system = sys_locale::get_locale().unwrap_or_else(|| "en-US".into());
        let mut locale: Locale = system.replace('_', "-").parse()?;
        LocaleCanonicalizer::new_extended().canonicalize(&mut locale);
        Ok(locale)
    }

    fn matched(&self, _matcher: NumberLocaleMatcher) -> anyhow::Result<Option<Locale>> {
        // Pinned Chromium's default BestFit policy is Prefix, just like explicit Lookup.
        // Negotiation must choose that prefix before ICU performs per-item data fallback.
        let requested = self
            .0
            .iter()
            .map(|tag| parse_requested(tag))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let canonicalizer = LocaleCanonicalizer::new_extended();
        for mut locale in requested.into_iter().flatten() {
            canonicalizer.canonicalize(&mut locale);
            if let Some(matched) = lookup_prefix(locale) {
                return Ok(Some(matched));
            }
        }
        Ok(None)
    }
}

// This data index contains "und" for storage, but undefined language is not a requested
// human-language match. Unicode options belong to the matched request, not its fallback data.
fn lookup_prefix(mut locale: Locale) -> Option<Locale> {
    if locale.id.language.is_unknown() {
        return None;
    }
    let unicode = std::mem::take(&mut locale.extensions.unicode);
    let mut prefix = locale.to_string();
    while !prefix.is_empty() {
        if AVAILABLE_LOCALES.binary_search(&prefix.as_str()).is_ok()
            || INHERITED_LOCALES.binary_search(&prefix.as_str()).is_ok()
        {
            let mut matched: Locale = prefix.parse().expect("valid official locale index");
            matched.extensions.unicode = unicode;
            return Some(matched);
        }
        let Some(mut end) = prefix.rfind('-') else {
            break;
        };
        // RFC 4647 removes an extension singleton together with its final subtag.
        while end >= 2 && prefix.as_bytes()[end - 2] == b'-' {
            end -= 2;
        }
        prefix.truncate(end);
    }
    None
}

// Unicode permits 5..8-letter unregistered language subtags, while ICU's Language type
// stores 2..3 letters. Validate their remaining syntax via "und", then skip an unknown
// primary language during lookup. A transform extension's language does not affect numbers.
// Raw authored tags remain intact in NumberLocale.
fn parse_requested(tag: &str) -> anyhow::Result<Option<Locale>> {
    let mut parts: Vec<_> = tag.split('-').collect();
    let long = |part: &str| {
        (5..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphabetic())
    };
    let unknown = long(parts[0]);
    if unknown {
        parts[0] = "und";
    }
    for index in 1..parts.len().saturating_sub(1) {
        if parts[index].eq_ignore_ascii_case("x") {
            break;
        }
        if parts[index].eq_ignore_ascii_case("t") && long(parts[index + 1]) {
            parts[index + 1] = "und";
        }
    }
    let locale = parts.join("-").parse()?;
    Ok((!unknown).then_some(locale))
}
impl From<&str> for NumberLocale {
    fn from(locale: &str) -> Self {
        Self(vec![locale.to_owned()])
    }
}
impl From<String> for NumberLocale {
    fn from(locale: String) -> Self {
        Self(vec![locale])
    }
}
#[cfg(test)]
mod tests;
