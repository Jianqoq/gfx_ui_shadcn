//! Owner-scoped trigger/popup subscriptions; no pointer geometry or scheduling policy here.
use super::PopoverHoverOptions;
use crate::{
    anchored::{AnchorRect, InlinePoint, Placement},
    bindings::Bindings,
    dialog::{DialogContext, model::Model},
};
use gfx_ui::{build::BuildContext, ids::ElementId, interaction::WindowPointer, var::StateCell};
#[derive(Clone)]
pub(crate) struct HoverLink<P: Clone + 'static> {
    context: DialogContext<P>,
    id: ElementId,
    lease: u64,
}
impl<P: Clone + 'static> HoverLink<P> {
    fn active_model(&self) -> Option<Model<P>> {
        let model = self.context.model().ok()?;
        let active = model.0.state.borrow().trigger.get_val() == Some(self.id);
        active.then_some(model)
    }

    pub(in crate::dialog) fn active_trigger_model(&self) -> Option<Model<P>> {
        let model = self.active_model()?;
        let current = model.0.triggers.borrow().get(&self.id)?.lease;
        (current == self.lease).then_some(model)
    }

    pub(crate) fn is_active_reference(&self) -> bool {
        self.active_model().is_some()
    }

    /// The active reference may have a pointer sample. An inactive link has no reference.
    pub(crate) fn active_reference_point(&self) -> Option<Option<InlinePoint>> {
        let model = self.active_model()?;
        Some(
            model
                .0
                .inline_point
                .get()
                .and_then(|(id, point)| (id == self.id).then_some(point)),
        )
    }

    pub(crate) fn enter(&self, pointer: WindowPointer<'_>) -> anyhow::Result<()> {
        if let Ok(model) = self.context.model()
            && model
                .hover_entry(self.id)
                .is_some_and(|(lease, _)| lease == self.lease)
        {
            model.hover_enter(self.id, pointer)?;
        }
        Ok(())
    }
    pub(crate) fn leave(&self, pointer: WindowPointer<'_>) -> anyhow::Result<()> {
        if let Ok(model) = self.context.model()
            && model
                .hover_entry(self.id)
                .is_some_and(|(lease, _)| lease == self.lease)
        {
            model.hover_leave(self.id, pointer)?;
        }
        Ok(())
    }
}
impl<P: Clone + 'static> DialogContext<P> {
    pub(crate) fn register_hover(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        source: &StateCell<PopoverHoverOptions>,
        bindings: &Bindings,
    ) -> anyhow::Result<HoverLink<P>> {
        let model = self.validate(ctx)?;
        source.get_val().validate()?;
        let accepted = StateCell::new(source.get_val());
        let output = accepted.clone();
        let reporter = ctx.error_reporter();
        bindings.watch(source, move |options| match options.validate() {
            Ok(()) => output.set_if_changed(options),
            Err(error) => reporter.report(error),
        });
        let (lease, disabled, geometry) = {
            let mut entries = model.0.triggers.borrow_mut();
            let entry = entries
                .get_mut(&id)
                .ok_or_else(|| anyhow::anyhow!("hover owner is not a registered trigger"))?;
            entry.hover = Some(accepted.clone());
            (entry.lease, entry.disabled.clone(), entry.geometry.clone())
        };
        let context = self.clone();
        bindings.watch(&accepted, move |_| {
            if let Ok(m) = context.model() {
                m.hover_entry_changed(id);
            }
        });
        let context = self.clone();
        bindings.watch(&disabled, move |_| {
            if let Ok(m) = context.model() {
                m.hover_entry_changed(id);
            }
        });
        if let Some(geometry) = geometry {
            let context = self.clone();
            bindings.watch(&geometry, move |_| {
                if let Ok(m) = context.model() {
                    m.hover_entry_changed(id);
                }
            });
        }
        let context = self.clone();
        bindings.on_retire(move || {
            if let Ok(m) = context.model() {
                let current =
                    m.0.triggers
                        .borrow()
                        .get(&id)
                        .is_some_and(|entry| entry.lease == lease);
                if current {
                    m.0.triggers.borrow_mut().get_mut(&id).unwrap().hover = None;
                    m.hover_entry_changed(id);
                }
            }
        });
        Ok(HoverLink {
            context: self.clone(),
            id,
            lease,
        })
    }
    pub(crate) fn register_hover_popup(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        bounds: &StateCell<Option<AnchorRect>>,
        placement: &StateCell<Option<Placement>>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        let context = self.clone();
        bindings.watch(bounds, move |bounds| {
            if let Ok(m) = context.model()
                && m.0.lifecycle.popup.get() == Some(id)
            {
                m.0.hover.borrow_mut().popup = bounds;
            }
        });
        let context = self.clone();
        bindings.watch(placement, move |placement| {
            if let Ok(m) = context.model()
                && m.0.lifecycle.popup.get() == Some(id)
            {
                m.0.hover.borrow_mut().placement = placement;
            }
        });
        let context = self.clone();
        bindings.on_retire(move || {
            if let Ok(m) = context.model()
                && m.0.lifecycle.popup.get() == Some(id)
            {
                let mut h = m.0.hover.borrow_mut();
                h.popup = None;
                h.placement = None;
                h.over_popup = false;
                h.corridor = None;
                h.cancel_timer();
            }
        });
        Ok(())
    }
    pub(crate) fn hover_popup_enter(&self, id: ElementId) -> anyhow::Result<()> {
        if let Ok(model) = self.model()
            && model.can_hover_close()
            && (model.0.kind.get() != super::super::PopupKind::Tooltip
                || model.0.passive.hoverable.get())
            && model.0.lifecycle.popup.get() == Some(id)
        {
            let mut h = model.0.hover.borrow_mut();
            h.over_popup = true;
            h.corridor = None;
            h.cancel_timer();
            drop(h);
            model.update_hover_listener();
        }
        Ok(())
    }
    pub(crate) fn hover_popup_leave(
        &self,
        id: ElementId,
        pointer: WindowPointer<'_>,
    ) -> anyhow::Result<()> {
        if let Ok(model) = self.model()
            && model.can_hover_close()
            && (model.0.kind.get() != super::super::PopupKind::Tooltip
                || model.0.passive.hoverable.get())
            && model.0.lifecycle.popup.get() == Some(id)
        {
            model.0.hover.borrow_mut().over_popup = false;
            if model.hover_trigger_at(pointer).is_none() {
                model.queue_hover_close()?;
            }
            model.update_hover_listener();
        }
        Ok(())
    }
}
