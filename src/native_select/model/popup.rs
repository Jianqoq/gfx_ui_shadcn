//! A native popup previews an option without changing the owner's actual selectedness.
use super::*;
#[derive(Default)]
pub(super) struct Popup {
    pub active: StateCell<Option<ElementId>>,
    candidate_index: Cell<Option<usize>>,
    preview: RefCell<Option<Preview>>,
    pub typing: RefCell<super::navigation::Typeahead>,
}
struct Preview {
    list_index: usize,
    caption: String,
}
impl NativeSelectContext {
    pub fn is_open(&self) -> anyhow::Result<bool> {
        Ok(self.model()?.view().open.get_val())
    }
}
impl Model {
    pub fn popup_active(&self) -> StateCell<Option<ElementId>> {
        self.0.popup.active.clone()
    }
    fn set_popup_active(&self, id: Option<ElementId>) {
        let previous = self.0.popup.active.get_val();
        if previous == id {
            return;
        }
        let nodes = self.0.nodes.borrow();
        for (id, highlighted) in [(previous, false), (id, true)] {
            if let Some(node) = id.and_then(|id| nodes.get(&id)).and_then(Weak::upgrade) {
                node.highlighted.set_if_changed(highlighted);
            }
        }
        drop(nodes);
        self.0.popup.active.set_if_changed(id);
        self.0.redraw.set(true);
    }
    pub(super) fn publish_caption(&self) {
        let caption = if self.0.view.multiple.get_val() {
            Some(String::new())
        } else if self.0.view.open.get_val() {
            self.0
                .popup
                .preview
                .borrow()
                .as_ref()
                .map(|p| p.caption.clone())
        } else {
            None
        };
        let text = caption.unwrap_or_else(|| {
            let s = self.0.selection.borrow();
            s.index()
                .map_or_else(String::new, |i| s.options[i].display())
        });
        self.0.view.text.set_if_changed(text);
    }
    pub(super) fn live_list_item(&self, id: ElementId) -> bool {
        self.0
            .nodes
            .borrow()
            .get(&id)
            .and_then(Weak::upgrade)
            .is_some_and(|n| n.alive.get())
            || self
                .0
                .groups
                .borrow()
                .get(&id)
                .and_then(Weak::upgrade)
                .is_some_and(|g| g.alive.get())
    }
    fn live_list_key(&self, index: usize) -> Option<ElementId> {
        self.0
            .list_order
            .borrow()
            .iter()
            .copied()
            .filter(|id| self.live_list_item(*id))
            .nth(index)
    }
    fn list_value(&self, id: ElementId) -> Option<usize> {
        if self
            .0
            .prepared
            .get()
            .is_some_and(|(_, epoch)| epoch == self.0.epoch.get())
        {
            return self.0.list_indices.borrow().get(&id).copied();
        }
        self.0
            .list_order
            .borrow()
            .iter()
            .copied()
            .filter(|id| self.live_list_item(*id))
            .position(|key| key == id)
    }
    pub(super) fn refresh_popup_candidate(&self) {
        if self.0.view.open.get_val() {
            let id = self
                .0
                .popup
                .candidate_index
                .get()
                .and_then(|i| self.live_list_key(i));
            self.set_popup_active(id);
        }
    }
    pub(super) fn refresh_accessibility_popup_focus(&self) {
        // System selection follows the restored actual value unless a keyboard preview
        // already owns the popup. A frozen controlled value must not focus the rejected value.
        if self.0.view.open.get_val()
            && !self.0.view.multiple.get_val()
            && self.0.popup.preview.borrow().is_none()
        {
            let id = {
                let s = self.0.selection.borrow();
                s.index().map(|i| s.options[i].key)
            };
            self.set_popup_value(id);
        }
    }
    fn set_popup_value(&self, id: Option<ElementId>) {
        self.0
            .popup
            .candidate_index
            .set(id.and_then(|id| self.list_value(id)));
        self.set_popup_active(id);
    }
    pub fn toggle_open(&self) -> anyhow::Result<()> {
        if self.0.view.open.get_val() {
            return self.dismiss_popup();
        }
        if self.0.view.disabled.get_val() || self.0.view.multiple.get_val() {
            return Ok(());
        }
        self.0.popup.preview.borrow_mut().take();
        self.0.popup.typing.borrow_mut().clear();
        let id = {
            let s = self.0.selection.borrow();
            s.index().map(|i| s.options[i].key)
        };
        self.0.view.open.set_if_changed(true);
        self.set_popup_value(id);
        self.request_reveal(id);
        Ok(())
    }
    /// Pointer highlight is local to the popup; unlike keyboard preview, it does not change
    /// the owner's displayed caption or become a value when the popup is dismissed.
    pub fn hover_option(&self, id: ElementId) {
        if !self.0.view.open.get_val() || self.0.view.disabled.get_val() {
            return;
        }
        self.refresh_availability();
        let allowed = self
            .0
            .nodes
            .borrow()
            .get(&id)
            .and_then(Weak::upgrade)
            .is_some_and(|node| {
                node.alive.get()
                    && !node.disabled.get_val()
                    && !node.hidden.get_val()
                    && node.group_id.get_val().is_none_or(|id| {
                        self.0
                            .groups
                            .borrow()
                            .get(&id)
                            .and_then(Weak::upgrade)
                            .is_some_and(|group| group.alive.get() && !group.disabled.get_val())
                    })
            });
        if allowed {
            self.set_popup_value(Some(id));
        }
    }
    pub(super) fn preview_option(&self, id: ElementId) {
        self.set_popup_value(Some(id));
        if let Some(index) = self.0.popup.candidate_index.get() {
            let caption = self
                .0
                .selection
                .borrow()
                .options
                .iter()
                .find(|o| o.key == id)
                .map_or_else(String::new, |o| o.display());
            self.0.popup.preview.replace(Some(Preview {
                list_index: index,
                caption,
            }));
            self.publish_caption();
        }
    }
    /// Clear presentation before notifications. Chromium queues native input/change until the
    /// popup is closed; handlers must never observe the old open state or a stale preview.
    pub(super) fn discard_popup(&self) {
        self.0.view.open.set_if_changed(false);
        self.0.popup.preview.borrow_mut().take();
        self.0.popup.candidate_index.set(None);
        self.set_popup_active(None);
        self.0.popup.typing.borrow_mut().clear();
        self.publish_caption();
    }
    fn commit_popup_value(&self, index: usize) -> anyhow::Result<()> {
        // Native popup values are serialized list indices, not retained widget IDs. Resolve
        // against the current list even after removal, and honor the already authorized preview
        // when the owner/option was disabled while the popup was open.
        let id = self
            .live_list_key(index)
            .filter(|id| self.0.nodes.borrow().contains_key(id));
        self.commit(id, false, false, super::transaction::CommitSource::Popup)
    }
    pub fn dismiss_popup(&self) -> anyhow::Result<()> {
        if !self.0.view.open.get_val() {
            return Ok(());
        }
        let preview = self.0.popup.preview.borrow().as_ref().map(|p| p.list_index);
        self.discard_popup();
        if let Some(index) = preview {
            self.commit_popup_value(index)?;
        }
        Ok(())
    }
    pub(super) fn accept_popup(&self) -> anyhow::Result<()> {
        let candidate = self.0.popup.candidate_index.get();
        self.discard_popup();
        if let Some(index) = candidate {
            self.commit_popup_value(index)?;
        }
        Ok(())
    }
}
