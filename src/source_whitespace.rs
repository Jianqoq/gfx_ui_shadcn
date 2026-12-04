//! Display text for one anonymous inline item, independent of the caller's source string.

/// Collapse one literal inline run with Chromium's installed-component whitespace behavior.
pub(crate) fn collapse_inline_literal(source: &str) -> String {
    // Flex layout omits a raw text run consisting only of HTML ASCII whitespace,
    // including form feed. Inside a nonempty run, form feed remains a control character.
    if source.bytes().all(|byte| byte.is_ascii_whitespace()) {
        return String::new();
    }

    let mut text = String::with_capacity(source.len());
    let mut previous = None;
    let mut pending_space = None;
    for ch in source.chars() {
        if matches!(ch, ' ' | '\t' | '\r' | '\n') {
            if previous.is_some() {
                let has_segment_break = pending_space.get_or_insert(false);
                *has_segment_break |= ch == '\n';
            }
            continue;
        }

        // A newline adjacent to a zero-width space vanishes after the surrounding
        // collapsible characters have been grouped. Other internal runs emit one space.
        if pending_space
            .take()
            .is_some_and(|segment_break| keep_collapsed_space(segment_break, previous, ch))
        {
            text.push(' ');
        }
        text.push(ch);
        previous = Some(ch);
    }
    text
}

pub(crate) const ZERO_WIDTH_SPACE: char = '\u{200b}';

pub(crate) fn keep_collapsed_space(
    segment_break: bool,
    previous: Option<char>,
    next: char,
) -> bool {
    !segment_break || (previous != Some(ZERO_WIDTH_SPACE) && next != ZERO_WIDTH_SPACE)
}

#[cfg(test)]
mod tests {
    use super::collapse_inline_literal;

    #[test]
    fn collapses_literal_runs_while_preserving_nonbreaking_and_control_characters() {
        for (source, expected) in [
            ("", ""),
            (" \t\r\n\x0c ", ""),
            (" \tA \r\n  B ", "A B"),
            (" A\u{a0}\u{a0}B\t", "A\u{a0}\u{a0}B"),
            (" \u{a0}\u{a0} ", "\u{a0}\u{a0}"),
            ("甲\n乙", "甲 乙"),
            ("A\x0cB", "A\x0cB"),
            ("A\x0bB", "A\x0bB"),
            ("A \u{200b}\t\n B", "A \u{200b}B"),
            ("A \r\n \u{200b} B", "A\u{200b} B"),
            ("A\u{200b}  B", "A\u{200b} B"),
        ] {
            assert_eq!(collapse_inline_literal(source), expected, "{source:?}");
        }
    }
}
