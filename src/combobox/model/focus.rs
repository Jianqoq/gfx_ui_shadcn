//! Deferred focus names real native owners; popup input layout can commit after the trigger key.
use super::*;
use gfx_ui::scene::scene_ctx::SceneCtx;
#[derive(Clone, Copy)]
pub(super) struct Intent {
    input: bool,
    origin: Option<ElementId>,
    visible: bool,
    generation: u64,
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn queue_focus(&self, input: bool, origin: Option<ElementId>, visible: bool) {
        self.0.focus.replace(Some(Intent {
            input,
            origin,
            visible,
            generation: self.generation(),
        }));
        self.0.redraw.set(true);
    }
    pub fn flush_form_focus(&self, ctx: &mut SceneCtx) {
        if let Some(target) = self.0.form_focus.take()
            && (ctx.focused_element() == Some(target) || ctx.request_focus(target, true))
        {
            self.0.focus.take();
        }
    }

    pub fn flush_focus(&self, ctx: &mut SceneCtx) -> anyhow::Result<()> {
        self.flush_form_focus(ctx);
        let Some(intent) = *self.0.focus.borrow() else {
            return Ok(());
        };
        if !self.valid(intent.generation) || self.config()?.state.disabled.get_val() {
            self.0.focus.take();
            return Ok(());
        }
        if !intent.input && self.0.input_inside_popup.get_val() {
            // The popup editor still owns keyboard input during exit. Restoring
            // here while it is mounted cuts its focus short, and an interrupted
            // close must drop the return request when the popup opens again.
            if self.0.view.open.get_val() {
                self.0.focus.take();
                return Ok(());
            }
            if self.0.popup_present.get() {
                return Ok(());
            }
        }
        let target = if intent.input {
            self.0.input.get()
        } else {
            self.0.trigger.get()
        };
        let current = ctx.focused_element();
        if target.is_some() && current == target {
            self.0.focus.take();
            return Ok(());
        }
        if current.is_some() && current != intent.origin {
            self.0.focus.take();
            return Ok(());
        }
        if intent.input && (!self.0.view.open.get_val() || !self.0.input_visible.get()) {
            return Ok(());
        }
        if let Some(target) = target
            && ctx.request_focus(target, intent.visible)
        {
            self.0.focus.take();
        }
        Ok(())
    }
    pub fn publish_anchor(&self) {
        let anchor = if self.0.input_inside_popup.get_val() {
            self.0.trigger_anchor.get_val()
        } else {
            self.0.input_anchor.get_val()
        };
        self.0.anchor.set_if_changed(anchor);
    }
    pub fn trigger_controls(&self) -> gfx_ui::semantics::SemanticTargets {
        let c = self.context();
        gfx_ui::semantics::SemanticTargets::computed(move || {
            c.model()
                .ok()
                .filter(|m| m.0.view.open.get_val())
                .and_then(|m| {
                    if m.0.input_inside_popup.get_val() {
                        m.0.popup.get()
                    } else {
                        m.0.list.get()
                    }
                })
                .into_iter()
                .collect()
        })
    }
}
