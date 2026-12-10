//! Fixed-slot editing policies for the pinned Input OTP source.
use super::{InputOTPPasteTransformer, InputOTPPattern, InputOTPSelection};
use crate::text_field::{EditPolicy, Insertion, TextChangeReason};
use gfx_ui::{
    elements::TextSelection,
    lib::cosmic_text::{Cursor, FontSystem},
    text::Family,
    var::State,
};

pub(super) struct Policy {
    pub length: usize,
    pub pattern: Option<InputOTPPattern>,
    pub transform: State<Option<InputOTPPasteTransformer>>,
}

pub(super) fn input_family(fonts: &FontSystem) -> Family {
    // Chromium on Windows resolves the transparent monospace input to Consolas.
    // The generic Cosmic face can have a different advance even with the same -.5em
    // tracking. That difference is amplified by the compressed hit targets.
    if cfg!(target_os = "windows")
        && fonts
            .db()
            .faces()
            .any(|face| face.families.iter().any(|(name, _)| name == "Consolas"))
    {
        Family::Name("Consolas")
    } else {
        Family::Monospace
    }
}

pub(super) fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Rust strings keep complete scalars. Snap a requested half-surrogate endpoint
/// outward for a selection and truncate before it when enforcing maximum length.
fn byte_at(text: &str, offset: usize, after: bool) -> usize {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units == offset {
            return byte;
        }
        units += ch.len_utf16();
        if units > offset {
            return byte + if after { ch.len_utf8() } else { 0 };
        }
    }
    text.len()
}

fn byte_range(text: &str, selection: TextSelection) -> (usize, usize, bool) {
    let active = selection
        .active()
        .map_or(0, |cursor| cursor.index)
        .min(text.len());
    let anchor = selection
        .anchor()
        .map_or(active, |cursor| cursor.index)
        .min(text.len());
    (active.min(anchor), active.max(anchor), active < anchor)
}

pub(super) fn selection_in(text: &str, selection: TextSelection) -> InputOTPSelection {
    let (start, end, backward) = byte_range(text, selection);
    InputOTPSelection {
        start: units(&text[..start]),
        end: units(&text[..end]),
        backward,
    }
}

fn select(text: &str, start: usize, end: usize, backward: bool) -> TextSelection {
    let from = Cursor::new(0, byte_at(text, start, false));
    let to = Cursor::new(0, byte_at(text, end, start != end));
    if backward {
        TextSelection::new(Some(to), Some(from))
    } else {
        TextSelection::new(Some(from), Some(to))
    }
}

impl Policy {
    fn transformed_paste(&self, reason: TextChangeReason) -> Option<InputOTPPasteTransformer> {
        if reason == TextChangeReason::Paste {
            self.transform.get_ref().clone()
        } else {
            None
        }
    }
}
impl EditPolicy for Policy {
    fn insertion(
        &self,
        text: &str,
        selection: TextSelection,
        value: &str,
        reason: TextChangeReason,
    ) -> Insertion {
        let (start, end, _) = byte_range(text, selection);
        if let Some(transform) = self.transformed_paste(reason) {
            // A transformed paste truncates the *combined* value and may discard its suffix.
            // Native maxlength for an ordinary insertion only truncates the inserted portion.
            let transformed = transform(value);
            let mut candidate = format!("{}{}{}", &text[..start], transformed, &text[end..]);
            candidate.truncate(byte_at(&candidate, self.length, false));
            // The source validates before the single-line input removes line breaks.
            if !self.accepts(&candidate) {
                return Insertion::Ignore;
            }
            candidate.retain(|character| !matches!(character, '\r' | '\n'));
            return Insertion::FormattedPaste {
                selection: self.focus_selection(&candidate),
                text: candidate,
            };
        }
        let mut value = if reason == TextChangeReason::Paste {
            value.replace("\r\n", "\n").replace(['\r', '\n'], " ")
        } else {
            value.replace(['\r', '\n'], "")
        };
        let unselected = units(&text[..start]) + units(&text[end..]);
        let limit = self.length.saturating_sub(unselected);
        value.truncate(byte_at(&value, limit, false));
        if value.is_empty() && reason != TextChangeReason::SetValue {
            Insertion::Ignore
        } else {
            Insertion::ReplaceSelection(value)
        }
    }

    fn composition_preview(
        &self,
        text: &str,
        selection: TextSelection,
        value: &str,
    ) -> Option<(String, TextSelection)> {
        let Insertion::ReplaceSelection(inserted) =
            self.insertion(text, selection, value, TextChangeReason::Ime)
        else {
            return None;
        };
        let (start, end, _) = byte_range(text, selection);
        let mut candidate = text.to_owned();
        candidate.replace_range(start..end, &inserted);
        self.accepts(&candidate).then(|| {
            let caret = TextSelection::collapsed(Cursor::new(0, start + inserted.len()));
            (candidate, caret)
        })
    }

    fn accepts(&self, value: &str) -> bool {
        value.is_empty() || self.pattern.as_ref().is_none_or(|pattern| pattern(value))
    }

    fn focus_selection(&self, text: &str) -> TextSelection {
        let end = units(text);
        select(text, end.min(self.length.saturating_sub(1)), end, false)
    }

    fn selection_after(
        &self,
        text: &str,
        previous_text: &str,
        previous: TextSelection,
        current: TextSelection,
    ) -> TextSelection {
        let len = units(text);
        let InputOTPSelection { start, end, .. } = selection_in(text, current);
        if len == 0 || start != end || start == len && len < self.length {
            return current;
        }
        if start == 0 {
            return select(text, 0, 1, false);
        }
        if start == self.length {
            return select(text, start - 1, start, true);
        }
        if self.length > 1 && len > 1 {
            let previous = selection_in(previous_text, previous);
            let backward = start < previous.end;
            let inserting = previous.start == previous.end && previous.start < self.length;
            let target = start - usize::from(backward && !inserting);
            return select(text, target, target + 1, backward);
        }
        current
    }

    fn rejected_selection(
        &self,
        text: &str,
        previous: TextSelection,
        reason: TextChangeReason,
    ) -> TextSelection {
        // Ordinary browser edits have moved the caret when React restores the controlled
        // value. A formatter rejects its candidate earlier, while planning the paste.
        if reason == TextChangeReason::SetValue {
            return previous;
        }
        let end = TextSelection::collapsed(Cursor::new(0, text.len()));
        self.selection_after(text, text, previous, end)
    }
}
