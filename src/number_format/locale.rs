use super::data::AVAILABLE_LOCALES;
use icu_locale::LocaleCanonicalizer;
use icu_locale_core::{DataLocale, Locale};
use icu_locale_fallback::LocaleFallbacker;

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

    pub(super) fn resolve(&self) -> anyhow::Result<Locale> {
        // Intl validates every requested tag before choosing a supported language.
        let requested = self
            .0
            .iter()
            .map(|tag| parse_requested(tag))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let canonicalizer = LocaleCanonicalizer::new_extended();
        for mut locale in requested.into_iter().flatten() {
            canonicalizer.canonicalize(&mut locale);
            if supported(&locale) {
                return Ok(locale);
            }
        }
        // Only platform identifiers may use POSIX separators; authored tags remain strict.
        let system = sys_locale::get_locale().unwrap_or_else(|| "en-US".into());
        let mut locale: Locale = system.replace('_', "-").parse()?;
        canonicalizer.canonicalize(&mut locale);
        Ok(locale)
    }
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

// Decimal data deduplicates English into "und". That storage optimization does not mean
// English is unsupported. Negotiate against CLDR's locale index and retain all extensions.
fn supported(locale: &Locale) -> bool {
    let fallbacker = LocaleFallbacker::new().for_config(Default::default());
    let mut fallback = fallbacker.fallback_for(DataLocale::from(locale));
    while !fallback.get().is_unknown() {
        if AVAILABLE_LOCALES
            .binary_search(&fallback.get().to_string().as_str())
            .is_ok()
        {
            return true;
        }
        fallback.step();
    }
    false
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
