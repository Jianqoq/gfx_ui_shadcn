//! Deferred focus names real native owners; popup input layout can commit after the trigger key.
use super::*;
use gfx_ui::{interaction::component_event::ActivationSource, scene::scene_ctx::SceneCtx};

#[derive(Clone, Copy)]
pub(super) struct Transition {
    revision: u64,
    interaction: ComboboxFocusInteraction,
}
#[derive(Clone, Copy)]
enum Destination {
    Editor,
    Trigger,
    PopupTarget(ElementId),
}

impl Destination {
    fn is_entry(self) -> bool {
        !matches!(self, Self::Trigger)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Intent {
    destination: Destination,
    origin: Option<ElementId>,
    visible: bool,
    generation: u64,
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn record_focus_transition(
        &self,
        state: &ComboboxState<T>,
        open: bool,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
    ) {
        use ComboboxChangeReason as Reason;
        use ComboboxFocusInteraction as Interaction;
        let interaction = match (open, reason, source) {
            (true, Reason::Keyboard, _) => None,
            (_, Reason::EscapeKey, _) | (_, _, Some(ActivationSource::Keyboard)) => {
                Some(Interaction::Keyboard)
            }
            (_, Reason::InputPress | Reason::OutsidePress, _)
            | (_, _, Some(ActivationSource::Pointer { .. })) => Some(Interaction::Mouse),
            _ => None,
        };
        self.0
            .focus_transition
            .set(interaction.map(|interaction| Transition {
                revision: state.open.revision(),
                interaction,
            }));
    }

    pub fn focus_interaction(&self, state: &ComboboxState<T>) -> Option<ComboboxFocusInteraction> {
        self.0
            .focus_transition
            .get()
            .filter(|transition| transition.revision == state.open.revision())
            .map(|transition| transition.interaction)
    }

    pub fn clear_focus_intent(&self, input: bool) {
        let mut focus = self.0.focus.borrow_mut();
        if focus.is_some_and(|intent| intent.destination.is_entry() == input) {
            focus.take();
        }
    }

    pub fn queue_focus(&self, input: bool, origin: Option<ElementId>, visible: bool) {
        let destination = if input {
            Destination::Editor
        } else {
            Destination::Trigger
        };
        self.queue_focus_to(destination, origin, visible);
    }

    pub fn queue_popup_focus(
        &self,
        target: Option<ElementId>,
        origin: Option<ElementId>,
        visible: bool,
    ) {
        self.queue_focus_to(
            target.map_or(Destination::Editor, Destination::PopupTarget),
            origin,
            visible,
        );
    }

    fn queue_focus_to(&self, destination: Destination, origin: Option<ElementId>, visible: bool) {
        self.0.focus.replace(Some(Intent {
            destination,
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
        let entering = intent.destination.is_entry();
        if !entering && self.0.input_inside_popup.get_val() {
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
        let (target, requires_editor) = match intent.destination {
            Destination::PopupTarget(id) if ctx.tree.has_node(id) => (Some(id), false),
            Destination::PopupTarget(_) | Destination::Editor => (self.0.input.get(), true),
            Destination::Trigger => (self.0.trigger.get(), false),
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
        if entering
            && (!self.0.view.open.get_val() || requires_editor && !self.0.input_visible.get())
        {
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
