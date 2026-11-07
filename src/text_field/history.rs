//! Browser-like native typing groups, separate from callbacks, IME and buffer ownership.
use gfx_ui::elements::TextSelection;
use std::collections::VecDeque;
#[derive(Clone)]
pub(super) struct Snapshot {
    pub text: String,
    pub selection: TextSelection,
}
impl Snapshot {
    fn continues(&self, next: &Self) -> bool {
        let position = |cursor: Option<gfx_ui::lib::cosmic_text::Cursor>| {
            cursor.map(|cursor| (cursor.line, cursor.index))
        };
        self.text == next.text
            && position(self.selection.anchor()) == position(next.selection.anchor())
            && position(self.selection.active()) == position(next.selection.active())
    }
}
#[derive(Clone)]
pub(super) struct Edit {
    pub before: Snapshot,
    pub after: Snapshot,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Insert,
    Backward,
    Forward,
    Isolated,
}
#[derive(Default)]
pub(super) struct History {
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
    open: Option<Kind>,
}
impl History {
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.seal();
    }
    pub fn seal(&mut self) {
        self.open = None;
    }
    pub fn record(&mut self, before: Snapshot, after: Snapshot, kind: Kind) {
        self.redo.clear();
        // Official native typing groups coalesce adjacent insertions or same-direction deletes.
        // Typing after a delete stays in its open group; starting a delete after typing seals it.
        let merge = kind != Kind::Isolated
            && self
                .open
                .is_some_and(|previous| previous == kind || kind == Kind::Insert)
            && self
                .undo
                .back()
                .is_some_and(|edit| edit.after.continues(&before));
        if merge {
            self.undo.back_mut().unwrap().after = after;
        } else {
            self.undo.push_back(Edit { before, after });
            if self.undo.len() > 100 {
                self.undo.pop_front();
            }
        }
        self.open = (kind != Kind::Isolated).then_some(kind);
    }
    pub fn next(&self, redo: bool) -> Option<Edit> {
        if redo {
            self.redo.last()
        } else {
            self.undo.back()
        }
        .cloned()
    }
    pub fn commit(&mut self, redo: bool) {
        if redo {
            if let Some(edit) = self.redo.pop() {
                self.undo.push_back(edit);
            }
        } else if let Some(edit) = self.undo.pop_back() {
            self.redo.push(edit);
        }
        self.seal();
    }
    pub fn available(&self) -> (bool, bool) {
        (!self.undo.is_empty(), !self.redo.is_empty())
    }
}
