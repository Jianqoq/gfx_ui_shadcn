//! Editing transactions, composition and bounded history; no layout or input-event routing.
use super::{Mode, TextChange, TextChangeReason, TextFieldEvents, TextFieldState};
use crate::bindings::Bindings;
use gfx_ui::{
    elements::{TextEditHandle, TextSelection},
    lib::cosmic_text::{Cursor, FontSystem, Motion},
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
use unicode_properties::UnicodeEmoji;
use unicode_segmentation::UnicodeSegmentation;
#[derive(Clone)]
struct Snapshot {
    text: String,
    selection: TextSelection,
}
#[derive(Clone)]
struct Edit {
    before: Snapshot,
    after: Snapshot,
}
#[derive(Default)]
struct History {
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
}
impl History {
    fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}
struct Composition {
    base: Snapshot,
}
pub(crate) struct Editor {
    pub state: TextFieldState,
    pub display: State<String>,
    pub focused: StateCell<bool>,
    pub revision: StateCell<u64>,
    pub active: StateCell<bool>,
    pub handle: TextEditHandle,
    pub mode: Mode,
    events: TextFieldEvents,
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
    ) -> Rc<Self> {
        handle.replace(&mode.source(&state.value.get_ref()));
        let this = Rc::new(Self {
            state: state.clone(),
            display: State::new(handle.text()),
            focused: StateCell::new(false),
            revision: StateCell::new(0),
            active: StateCell::new(true),
            handle,
            mode,
            events,
            history: RefCell::default(),
            composition: RefCell::default(),
            publishing: Cell::new(false),
        });
        let editor = this.clone();
        let source = state.value.clone();
        let watcher = state.value.watch(move || {
            if !editor.active.get_val() || editor.publishing.get() {
                return;
            }
            editor.composition.borrow_mut().take();
            if editor
                .handle
                .replace(&editor.mode.source(&source.get_ref()))
            {
                editor.history.borrow_mut().clear();
            }
            editor.refresh();
        });
        scope.on_retire(move || drop(watcher));
        let editor = this.clone();
        scope.on_retire(move || editor.active.set(false));
        this
    }
    pub fn intercept_key(
        &self,
        ctx: &mut gfx_ui::build::BuildContext,
        key: &gfx_ui::input::Key,
        modifiers: gfx_ui::input::ModifiersState,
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
    pub fn selection_changed(&self) {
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
        record: bool,
    ) -> anyhow::Result<bool> {
        let after = self.snapshot();
        if before.text == after.text {
            self.refresh();
            return Ok(false);
        }
        let revision = self.state.value.revision();
        let mut change = TextChange {
            value: &after.text,
            reason,
            cancelled: false,
        };
        let result = self
            .events
            .on_change
            .as_ref()
            .map_or(Ok(()), |f| f(&mut change));
        if self.state.value.revision() != revision {
            self.refresh();
            result?;
            return Ok(false);
        }
        if result.is_err() || change.cancelled || !self.editable() {
            self.restore(&before);
            result?;
            return Ok(false);
        }
        // The source's own observer need not replace the buffer that already contains this value.
        self.publishing.set(true);
        self.state.value.set_if_changed(after.text.clone());
        self.publishing.set(false);
        // A reentrant application observer owns any newer publication and its display state.
        if self.state.value.revision() != revision.wrapping_add(1) {
            self.handle
                .replace(&self.mode.source(&self.state.value.get_ref()));
            self.history.borrow_mut().clear();
            self.refresh();
            return Ok(false);
        }
        if record {
            let mut history = self.history.borrow_mut();
            history.redo.clear();
            history.undo.push_back(Edit { before, after });
            if history.undo.len() > 100 {
                history.undo.pop_front();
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
        self.handle.insert(&self.mode.inserted(value));
        self.publish(before, reason, true)
    }
    pub fn set_value(&self, value: &str) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let before = self.snapshot();
        self.handle.replace(&self.mode.source(value));
        self.publish(before, TextChangeReason::SetValue, true)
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
        self.publish(before, TextChangeReason::Input, true)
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
        self.publish(before, TextChangeReason::Cut, true)
    }
    pub fn copy(&self) -> anyhow::Result<()> {
        if self.active.get_val() && !self.state.disabled.get_val() {
            self.handle.selection().copy_to_clipboard()?;
        }
        Ok(())
    }
    pub fn move_cursor(&self, font: &mut FontSystem, motion: Motion, extend: bool) {
        if !self.active.get_val() || self.state.disabled.get_val() {
            return;
        }
        self.cancel_composition();
        self.handle.move_cursor(font, motion, extend);
        self.selection_changed();
    }
    pub fn undo(&self, redo: bool) -> anyhow::Result<bool> {
        if !self.editable() {
            return Ok(false);
        }
        self.cancel_composition();
        let entry = {
            let h = self.history.borrow();
            if redo {
                h.redo.last().cloned()
            } else {
                h.undo.back().cloned()
            }
        };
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
            false,
        )? {
            return Ok(false);
        }
        let mut h = self.history.borrow_mut();
        if redo {
            h.redo.pop();
            h.undo.push_back(entry);
        } else {
            h.undo.pop_back();
            h.redo.push(entry);
        }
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
            f(&self.state.value.get_ref())?;
        }
        Ok(())
    }
}
