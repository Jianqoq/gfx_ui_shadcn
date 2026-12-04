//! Windows choices for the reference theme's `Inter, sans-serif` stack.
use gfx_ui::{lib::cosmic_text::Fallback, text::FontScript};

pub(super) struct WindowsFallback;

impl Fallback for WindowsFallback {
    fn script_fallback(&self, script: FontScript, locale: &str) -> &[&'static str] {
        match script {
            FontScript::Arabic => {
                let mut subtags = locale
                    .split(['-', '_'])
                    .take_while(|subtag| subtag.len() > 1);
                let language = subtags.next().unwrap_or_default();
                if ["ar", "fa", "ur", "ps"]
                    .iter()
                    .any(|tag| language.eq_ignore_ascii_case(tag))
                    || subtags.any(|tag| tag.eq_ignore_ascii_case("Arab"))
                {
                    &["Segoe UI", "Arial"]
                } else {
                    &["Arial", "Segoe UI"]
                }
            }
            FontScript::Han => han_families(locale),
            // Chromium's Windows sans-serif fallback uses Arial for Hebrew across
            // the tested Hebrew, Yiddish and English document languages.
            FontScript::Hebrew => &["Arial"],
            _ => &[],
        }
    }

    fn common_fallback(&self) -> &[&'static str] {
        &[]
    }

    fn forbidden_fallback(&self) -> &[&'static str] {
        &[]
    }
}

fn han_families(locale: &str) -> &'static [&'static str] {
    const SIMPLIFIED: &[&str] = &["Microsoft YaHei", "Noto Sans SC", "Noto Sans CJK SC"];
    const TRADITIONAL: &[&str] = &["Microsoft JhengHei", "Noto Sans TC", "Noto Sans CJK TC"];
    let mut subtags = locale
        .split(['-', '_'])
        .take_while(|subtag| subtag.len() > 1);
    let language = subtags.next().unwrap_or_default();
    if language.eq_ignore_ascii_case("ja") {
        return &["Yu Gothic", "Meiryo", "Noto Sans JP"];
    }
    if language.eq_ignore_ascii_case("ko") {
        return &["Malgun Gothic", "Noto Sans KR"];
    }
    if language.eq_ignore_ascii_case("zh") || language.eq_ignore_ascii_case("yue") {
        let region = |tag: &str| subtags.clone().any(|value| value.eq_ignore_ascii_case(tag));
        if region("Hans") {
            return SIMPLIFIED;
        }
        if language.eq_ignore_ascii_case("yue")
            || ["Hant", "TW", "HK", "MO"].iter().any(|tag| region(tag))
        {
            return TRADITIONAL;
        }
        return SIMPLIFIED;
    }
    &["Noto Sans SC", "Noto Sans CJK SC", "Microsoft YaHei"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_language_selects_sans_serif_choices() {
        for tag in ["ar", "ar-SA", "fa", "ur", "ps", "ku-Arab"] {
            assert_eq!(
                WindowsFallback.script_fallback(FontScript::Arabic, tag)[0],
                "Segoe UI"
            );
        }
        assert_eq!(
            WindowsFallback.script_fallback(FontScript::Arabic, "en-US")[0],
            "Arial"
        );
        for (tag, name) in [
            ("en", "Noto Sans SC"),
            ("ja", "Yu Gothic"),
            ("ko", "Malgun Gothic"),
            ("zh-CN", "Microsoft YaHei"),
            ("zh-TW", "Microsoft JhengHei"),
            ("zh-HK", "Microsoft JhengHei"),
            ("zh-SG", "Microsoft YaHei"),
            ("zh-MO", "Microsoft JhengHei"),
            ("zh-Hans", "Microsoft YaHei"),
            ("zh-Hant", "Microsoft JhengHei"),
            ("yue", "Microsoft JhengHei"),
            ("yue-Hans", "Microsoft YaHei"),
            ("zh-x-MO", "Microsoft YaHei"),
        ] {
            assert_eq!(
                WindowsFallback.script_fallback(FontScript::Han, tag)[0],
                name
            );
        }
    }
}
