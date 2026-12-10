//! Editing transactions, composition and bounded history; no layout or input-event routing.
use super::{
    Mode, TextChange, TextChangeReason, TextFieldEvents, TextFieldState,
    history::{History, Kind, Snapshot},
};
use crate::bindings::Bindings;
use gfx_ui::{
    elements::{TextEditHandle, TextSelection},
    interaction::component_event::FocusOrigin,
    lib::cosmic_text::{Cursor, FontSystem, Motion},
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use unicode_properties::UnicodeEmoji;
use unicode_segmentation::UnicodeSegmentation;
struct Composition {
    base: Snapshot,
}
pub(crate) enum Insertion {
    Ignore,
    ReplaceSelection(String),
    FormattedPaste {
        text: String,
        selection: TextSelection,
    },
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Publication {
    Edit,
    FormattedPaste,
    History,
    SearchClear,
    Typing,
    Backward,
    Forward,
}
impl Publication {
    fn insertion(reason: TextChangeReason) -> Self {
        if reason == TextChangeReason::Input {
            Self::Typing
        } else {
            Self::Edit
        }
    }
    fn kind(self) -> Kind {
        match self {
            Self::Typing => Kind::Insert,
            Self::Backward => Kind::Backward,
            Self::Forward => Kind::Forward,
            _ => Kind::Isolated,
        }
    }
}

/// A composite can constrain one retained editor while keeping its native commands and history.
/// Planning runs before any buffer mutation because application callbacks may replace the source.
pub(crate) trait EditPolicy {
    fn insertion(
        &self,
        text: &str,
        selection: TextSelection,
        value: &str,
        reason: TextChangeReason,
    ) -> Insertion;
    fn composition_preview(
        &self,
        text: &str,
        selection: TextSelection,
        value: &str,
    ) -> Option<(String, TextSelection)>;
    fn accepts(&self, value: &str) -> bool;
    fn focus_selection(&self, text: &str) -> TextSelection;
    fn selection_after(
        &self,
        text: &str,
        previous_text: &str,
        previous: TextSelection,
        current: TextSelection,
    ) -> TextSelection;
    fn rejected_selection(
        &self,
        text: &str,
        previous: TextSelection,
        reason: TextChangeReason,
    ) -> TextSelection;
}
pub(crate) struct Editor {
    pub state: TextFieldState,
    pub display: State<String>,
    pub focused: StateCell<bool>,
    pub revision: StateCell<u64>,
    pub history_available: StateCell<(bool, bool)>,
    pub selection_available: StateCell<bool>,
    pub active: StateCell<bool>,
    pub handle: TextEditHandle,
    pub mode: Mode,
    events: TextFieldEvents,
    policy: Option<Rc<dyn EditPolicy>>,
    history: RefCell<History>,
    composition: RefCell<Option<Composition>>,
    publishing: Cell<bool>,
}
fn offset(text: &str, cursor: Cursor) -> usize {
    let mut start = 0;
    for (line, part) in text.split_inclusive('\n').enumerate() {
        if line == cursor.line {
            return (start + cursor.index.min(part.trim_end_matches('\n').len())).min(text.len());
        }
        start += part.len();
    }
    text.len()
}
fn cursor(text: &str, offset: usize) -> Cursor {
    let prefix = &text[..offset];
    let line = prefix.bytes().filter(|b| *b == b'\n').count();
    Cursor::new(line, prefix.rsplit('\n').next().unwrap_or("").len())
}
/// Browser editing treats emoji sequences as a unit but ordinary combining marks individually.
fn backward_start(text: &str, end: usize) -> usize {
    let prefix = &text[..end];
    let Some((last_start, last)) = prefix.char_indices().next_back() else {
        return 0;
    };
    if last.is_emoji_char()
        || matches!(
            last,
            '\u{fe0e}' | '\u{fe0f}' | '\u{20e3}' | '\u{e007f}' | '\u{1f3fb}'..='\u{1f3ff}'
        )
    {
        prefix
            .grapheme_indices(true)
            .next_back()
            .map_or(last_start, |(start, _)| start)
    } else {
        last_start
    }
}
impl Editor {
    pub fn new(
        scope: &Bindings,
        state: &TextFieldState,
        handle: TextEditHandle,
        mode: Mode,
        events: TextFieldEvents,
        policy: Option<Rc<dyn EditPolicy>>,
    ) -> Rc<Self> {
        debug_assert!(policy.is_none() || mode == Mode::SingleLine);
        let value = mode.source(&state.value.get_ref());
        handle.replace(&value);
        // Input initially places its caret at the end; Textarea starts at the beginning.
        // This is independent of focus, readonly or disabled presentation.
        if mode.is_single_line() {
            handle
                .selection()
                .set(TextSelection::collapsed(cursor(&value, value.len())));
        }
        let this = Rc::new(Self {
            state: state.clone(),
            display: State::new(handle.text()),
            focused: StateCell::new(false),
            revision: StateCell::new(0),
            history_available: StateCell::new((false, false)),
            selection_available: StateCell::new(handle.selection().has_selection()),
            active: StateCell::new(true),
            handle,
            mode,
            events,
            policy,
            history: RefCell::default(),
            composition: RefCell::default(),
            publishing: Cell::new(false),
        });
        let selected = this.selection_available.clone();
        let selection_watcher = this.handle.selection().watch(move |range| {
            selected.set_if_changed(range.has_range());
        });
        scope.on_retire(move || drop(selection_watcher));
        let editor = this.clone();
        let watcher = state.value.watch(move || {
            if editor.active.get_val() && !editor.publishing.get() {
                editor.sync_source();
            }
        });
        scope.on_retire(move || drop(watcher));
        let editor = this.clone();
        scope.on_retire(move || editor.active.set(false));
        this
    }
    fn sync_source(&self) {
        self.composition.borrow_mut().take();
        let text = self.mode.source(&self.state.value.get_ref());
        let previous = (self.policy.is_some() && self.focused.get_val()).then(|| self.snapshot());
        // An explicit external reset is a new editing session even for an identical value.
        // Otherwise an empty reset could keep an older secret available through Undo.
        self.history.borrow_mut().clear();
        if self.replace_value(&text)
            && let Some(previous) = previous
        {
            self.adjust_selection(previous.selection, Some(&previous.text));
        }
        self.refresh_history();
        self.refresh();
    }
    fn replace_value(&self, text: &str) -> bool {
        let changed = self.handle.replace(text);
        // Browser value assignment collapses to the new end only when the value changes.
        // Keeping this rule here avoids disabled/password-specific selection workarounds.
        if changed {
            self.handle
                .selection()
                .set(TextSelection::collapsed(cursor(text, text.len())));
        }
        changed
    }
    pub fn focus(&self, origin: FocusOrigin) {
        self.close_typing();
        // The same focused owner can receive a modality update before Enter. Apply the
        // projected editor's entry rule only on actual focus entry to preserve its selection.
        let entering = !self.focused.get_val();
        let policy = self.policy.as_ref().filter(|_| entering);
        let select_value = entering
            && self.mode.is_single_line()
            && matches!(origin, FocusOrigin::KeyboardNavigation { .. });
        if let Some(policy) = policy {
            self.handle
                .selection()
                .set(policy.focus_selection(&self.handle.text()));
        } else if select_value {
            self.handle.selection().select_all();
        }
        self.focused.set(true);
        if policy.is_some() || select_value {
            self.selection_changed();
        }
    }
    fn adjust_selection(&self, previous: TextSelection, previous_text: Option<&str>) {
        if self.focused.get_val()
            && let Some(policy) = &self.policy
        {
            let selection = self.handle.selection();
            let text = self.handle.text();
            selection.set(policy.selection_after(
                &text,
                previous_text.unwrap_or(&text),
                previous,
                selection.get(),
            ));
        }
    }
    pub fn selection_changed_from(&self, previous: TextSelection) {
        self.adjust_selection(previous, None);
        self.selection_changed();
    }
    pub fn accepts(&self, value: &str) -> bool {
        self.policy
            .as_ref()
            .is_none_or(|policy| policy.accepts(value))
    }
    pub fn intercept_key(
        &self,
        ctx: &mut gfx_ui::build::BuildContext,
        key: &gfx_ui::input::Key,
        modifiers: gfx_ui::input::ModifiersState,
        repeat: bool,
    ) -> anyhow::Result<bool> {
        let Some(handler) = &self.events.on_key_down else {
            return Ok(false);
        };
        // Copy before calling application policy: it may publish/reconfigure the same value.
        let value = self.handle.text();
        handler(
            ctx,
            super::TextKeyInput {
                key,
                modifiers,
                composing: self.composing(),
                repeat,
                value: &value,
                selection: self.handle.selection().get(),
            },
        )
    }
    pub fn editable(&self) -> bool {
        self.active.get_val() && !self.state.disabled.get_val() && !self.state.read_only.get_val()
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.handle.text(),
            selection: self.handle.selection().get(),
        }
    }
    fn restore(&self, snapshot: &Snapshot) {
        self.handle.replace(&snapshot.text);
        self.handle.selection().set(snapshot.selection);
        self.refresh();
    }
    fn refresh_history(&self) {
        let availability = self.history.borrow().available();
        // Publish one atomic pair outside history borrows: command observers can edit reentrantly.
        self.history_available.set_if_changed(availability);
    }
    pub fn close_typing(&self) {
        self.history.borrow_mut().seal();
    }
    pub fn selection_changed(&self) {
        self.close_typing();
        self.revision.set(self.revision.get_val().wrapping_add(1));
    }
    pub fn refresh(&self) {
        self.display.set_if_changed(self.handle.text());
        self.revision.set(self.revision.get_val().wrapping_add(1));
    }
    fn publish(
        &self,
        before: Snapshot,
        reason: TextChangeReason,
        publication: Publication,
    ) -> anyhow::Result<bool> {
        self.adjust_selection(before.selection, Some(&before.text));
        let after = self.snapshot();
        let changed = before.text != after.text;
        if !changed && publication != Publication::FormattedPaste {
            self.refresh();
            return Ok(false);
        }
        let revision = self.state.value.revision();
        if publication != Publication::FormattedPaste
            && let Some(policy) = &self.policy
        {
            let allowed = policy.accepts(&after.text);
            if !self.active.get_val() || self.state.value.revision() != revision {
                return Ok(false);
            }
            if !allowed {
                self.handle.replace(&before.text);
                self.handle.selection().set(policy.rejected_selection(
                    &before.text,
                    before.selection,
                    reason,
                ));
                self.refresh();
                return Ok(false);
            }
        }
        // Email can change its editable buffer without changing the submitted value.
        // Keeping both prevents a trailing space from turning Backspace into data loss.
        let value = self.mode.edited_value(&after.text);
        let value_changed = self.mode.edited_value(&before.text) != value;
        if value_changed || publication == Publication::FormattedPaste {
            let mut change = TextChange {
                value: &value,
                reason,
                cancelled: false,
            };
            let result = self
                .events
                .on_change
                .as_ref()
                .map_or(Ok(()), |f| f(&mut change));
            if !self.active.get_val() || self.state.value.revision() != revision {
                result?;
                return Ok(false);
            }
            if result.is_err() || change.cancelled || !self.editable() {
                self.restore(&before);
                result?;
                return Ok(false);
            }
        }
        if !changed {
            // The formatter's accepted paste can notify onChange even for the same value.
            // Keep the new selection without recording a redundant undo step or completion.
            self.refresh();
            return Ok(false);
        }
        if value_changed && self.state.value.get_ref().as_str() != value.as_ref() {
            // The source's own observer need not replace the buffer that already contains this value.
            self.publishing.set(true);
            self.state.value.set(value.into_owned());
            self.publishing.set(false);
            if !self.active.get_val() {
                return Ok(false);
            }
            // A reentrant application observer owns any newer publication and its display state.
            if self.state.value.revision() != revision.wrapping_add(1) {
                self.history.borrow_mut().clear();
                self.sync_source();
                return Ok(false);
            }
        }
        match publication {
            Publication::History => {}
            Publication::SearchClear => {
                // Clearing a query is a browser control action, not an undoable text edit.
                self.history.borrow_mut().clear();
                self.refresh_history();
            }
            _ => {
                self.history
                    .borrow_mut()
                    .record(before, after, publication.kind());
                self.refresh_history();
            }
        }
        self.refresh();
        Ok(true)
    }
    pub fn insert(&self, value: &str, reason: TextChangeReason) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let before = self.snapshot();
        if let Some(policy) = &self.policy {
            return self.insert_with_policy(policy.as_ref(), before, value, reason);
        }
        self.handle.insert(&self.mode.inserted(value));
        self.publish(before, reason, Publication::insertion(reason))
    }
    pub fn set_value(&self, value: &str) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let before = self.snapshot();
        if let Some(policy) = &self.policy {
            return self.insert_with_policy(
                policy.as_ref(),
                before,
                value,
                TextChangeReason::SetValue,
            );
        }
        self.replace_value(&self.mode.source(value));
        self.publish(before, TextChangeReason::SetValue, Publication::Edit)
    }
    pub fn clear_search(&self) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let before = self.snapshot();
        if before.text.is_empty() {
            return Ok(false);
        }
        self.replace_value("");
        self.publish(
            before,
            TextChangeReason::SearchClear,
            Publication::SearchClear,
        )
    }
    fn insert_with_policy(
        &self,
        policy: &dyn EditPolicy,
        before: Snapshot,
        value: &str,
        reason: TextChangeReason,
    ) -> anyhow::Result<bool> {
        let selection = if reason == TextChangeReason::SetValue {
            TextSelection::new(
                Some(Cursor::default()),
                Some(cursor(&before.text, before.text.len())),
            )
        } else {
            before.selection
        };
        let revision = self.state.value.revision();
        let insertion = policy.insertion(&before.text, selection, value, reason);
        if !self.editable() || self.state.value.revision() != revision {
            return Ok(false);
        }
        let publication = match insertion {
            Insertion::Ignore => return Ok(false),
            Insertion::ReplaceSelection(text) => {
                self.handle.selection().set(selection);
                self.handle.insert(&text);
                Publication::insertion(reason)
            }
            Insertion::FormattedPaste { text, selection } => {
                self.handle.replace(&text);
                self.handle.selection().set(selection);
                Publication::FormattedPaste
            }
        };
        self.publish(before, reason, publication)
    }
    pub fn delete(
        &self,
        font: &mut FontSystem,
        backward: bool,
        word: bool,
    ) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let before = self.snapshot();
        let selection = self.handle.selection();
        if !selection.get().has_range() {
            if word {
                self.handle.move_cursor(
                    font,
                    if backward {
                        Motion::LeftWord
                    } else {
                        Motion::RightWord
                    },
                    true,
                );
            } else if backward {
                let end = offset(&before.text, selection.get().active().unwrap_or_default());
                let start = backward_start(&before.text, end);
                selection.set(TextSelection::new(
                    Some(cursor(&before.text, start)),
                    Some(cursor(&before.text, end)),
                ));
            } else {
                self.handle.move_cursor(font, Motion::Right, true);
            }
        }
        self.handle.insert("");
        self.publish(
            before,
            TextChangeReason::Input,
            if backward {
                Publication::Backward
            } else {
                Publication::Forward
            },
        )
    }
    pub fn cut(&self) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let Some(value) = self.handle.selection().selected_text() else {
            return Ok(false);
        };
        gfx_ui::clipboard::set_text(value)?;
        let before = self.snapshot();
        self.handle.insert("");
        self.publish(before, TextChangeReason::Cut, Publication::Edit)
    }
    pub fn copy(&self) -> anyhow::Result<()> {
        if self.active.get_val() && !self.state.disabled.get_val() {
            self.handle.selection().copy_to_clipboard()?;
        }
        Ok(())
    }
    pub fn move_cursor(&self, font: &mut FontSystem, motion: Motion, extend: bool) {
        if !self.active.get_val() || self.state.disabled.get_val() || self.state.read_only.get_val()
        {
            return;
        }
        self.cancel_composition();
        self.close_typing();
        // Up and Down reach the endpoints in a browser's single-line input. The
        // glyph buffer's vertical motion needs an adjacent rendered line instead.
        let motion = match (self.mode, motion) {
            (Mode::SingleLine | Mode::Typed(_), Motion::Up) => Motion::BufferStart,
            (Mode::SingleLine | Mode::Typed(_), Motion::Down) => Motion::BufferEnd,
            (_, motion) => motion,
        };
        let previous = self.handle.selection().get();
        // A non-extending horizontal key collapses an existing browser input range at its
        // corresponding edge before the composite projects the next selected character.
        if self.policy.is_some()
            && !extend
            && previous.has_range()
            && matches!(motion, Motion::Left | Motion::Right)
            && let Some((anchor, active)) = previous.anchor().zip(previous.active())
        {
            let (start, end) = if anchor.index <= active.index {
                (anchor, active)
            } else {
                (active, anchor)
            };
            self.handle
                .selection()
                .set(TextSelection::collapsed(if motion == Motion::Left {
                    start
                } else {
                    end
                }));
        } else {
            self.handle.move_cursor(font, motion, extend);
        }
        self.selection_changed_from(previous);
    }
    pub fn undo(&self, redo: bool) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        self.close_typing();
        let entry = self.history.borrow().next(redo);
        let Some(entry) = entry else {
            return Ok(false);
        };
        let before = self.snapshot();
        self.restore(if redo { &entry.after } else { &entry.before });
        if !self.publish(
            before,
            if redo {
                TextChangeReason::Redo
            } else {
                TextChangeReason::Undo
            },
            Publication::History,
        )? {
            return Ok(false);
        }
        self.history.borrow_mut().commit(redo);
        self.refresh_history();
        Ok(true)
    }
    pub fn cancel_composition(&self) {
        let old = self.composition.borrow_mut().take();
        if let Some(old) = old {
            self.restore(&old.base);
        }
    }
    pub fn composing(&self) -> bool {
        self.composition.borrow().is_some()
    }
    pub fn preedit(&self, value: &str) {
        if value.is_empty() {
            self.cancel_composition();
            return;
        }
        if !self.editable() {
            return;
        }
        let base = self
            .composition
            .borrow()
            .as_ref()
            .map_or_else(|| self.snapshot(), |c| c.base.clone());
        if let Some(policy) = &self.policy {
            // A projected editor must enforce the same constraints before its slots, form
            // value and accessibility see a candidate. Keep the accepted edit until commit.
            let revision = self.state.value.revision();
            let preview = policy.composition_preview(&base.text, base.selection, value);
            if !self.editable() || self.state.value.revision() != revision {
                return;
            }
            self.composition.borrow_mut().replace(Composition { base });
            if let Some((text, selection)) = preview {
                let previous = self.snapshot();
                self.handle.replace(&text);
                self.handle.selection().set(selection);
                self.adjust_selection(previous.selection, Some(&previous.text));
                self.refresh();
            }
            return;
        }
        self.restore(&base);
        self.handle.insert(&self.mode.inserted(value));
        self.composition.borrow_mut().replace(Composition { base });
        self.refresh();
    }
    pub fn commit_ime(&self, value: &str) -> anyhow::Result<bool> {
        self.insert(value, TextChangeReason::Ime)
    }
    pub fn submit(&self) -> anyhow::Result<()> {
        if self.editable()
            && let Some(f) = &self.events.on_submit
        {
            // Controlled submit handlers can synchronously normalize or replace this source.
            // Release its borrow before application code runs rather than deferring the commit.
            let value = if matches!(self.mode, Mode::Typed(_)) {
                self.mode.edited_value(&self.handle.text()).into_owned()
            } else {
                self.state.value.get_ref().clone()
            };
            f(&value)?;
        }
        Ok(())
    }
}
