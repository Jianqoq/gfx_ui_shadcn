//! List scrolling is independent of selectedness and only consumes a pending reveal after layout.
use super::*;
use crate::native_select::scroll::{NativeSelectScrollSnapshot, Scroll};
impl NativeSelectContext {
    pub fn scroll_snapshot(&self) -> anyhow::Result<NativeSelectScrollSnapshot> {
        Ok(self.model()?.0.scroll.snapshot())
    }
    /// Programmatic list scrolling clamps to the committed range and never emits selection events.
    pub fn set_scroll_top(&self, top: f64) -> anyhow::Result<()> {
        self.model()?.0.scroll.set_top(top)?;
        Ok(())
    }
}
impl Model {
    pub fn user_scroll(&self, delta: f64, inline_only: bool) -> anyhow::Result<f64> {
        let view = &self.0.view;
        // Logical close/disable takes effect before stale committed geometry is replaced.
        let multiple = view.multiple.get_val();
        if view.disabled.get_val() || (!multiple && (inline_only || !view.open.get_val())) {
            return Ok(0.);
        }
        self.0.scroll.move_by(delta)
    }
    pub fn scroll(&self) -> &Scroll {
        &self.0.scroll
    }
    pub(super) fn request_reveal(&self, id: Option<ElementId>) {
        self.0.scroll.request(id);
        self.0.redraw.set(true);
    }
    pub(super) fn reveal_selection(&self) {
        let selection = self.0.selection.borrow();
        let id = selection.index().map(|i| selection.options[i].key);
        drop(selection);
        // A listbox's null selection does not post/cancel a ScrollToOption task. Preserve
        // the last valid queued identity when a setter clears selection in the same turn.
        if id.is_some() || !self.0.view.multiple.get_val() {
            self.request_reveal(id);
        }
    }
    pub fn layout_scroll(
        &self,
        tree: &gfx_ui::layout::LayoutTree,
        body: ElementId,
        content: f64,
        viewport: f64,
        dirty: bool,
    ) -> anyhow::Result<bool> {
        self.0.scroll.layout(
            tree,
            body,
            self.0.selection.borrow().options.iter().map(|o| o.key),
            content,
            viewport,
            dirty,
        )
    }
}
