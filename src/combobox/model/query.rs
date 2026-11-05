//! Source searches trim ECMAScript whitespace without rewriting the native editor's text.
pub(super) fn search_text(value: &str) -> &str {
    value.trim_matches(|c| {
        matches!(c,
            '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{00a0}' | '\u{1680}' |
            '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' |
            '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    })
}
#[cfg(test)]
mod tests {
    use super::search_text;
    #[test]
    fn ecmascript_whitespace_includes_bom_and_excludes_nel_and_zero_width_space() {
        for c in [
            9, 10, 11, 12, 13, 32, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004, 0x2005,
            0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000, 0xfeff,
        ] {
            let c = char::from_u32(c).unwrap();
            assert_eq!(search_text(&format!("{c}a b{c}")), "a b");
        }
        for c in ['\u{0085}', '\u{180e}', '\u{200b}'] {
            let text = format!("{c}value{c}");
            assert_eq!(search_text(&text), text);
        }
    }
}
