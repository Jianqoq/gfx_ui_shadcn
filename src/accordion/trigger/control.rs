//! ARIA-disabled disclosure policy, separate from the visual recipe.
use crate::{
    accordion::{AccordionItemContext, item_model::ItemReading},
    bindings::Bindings,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    errors::Result,
    interaction::ActivationKeys,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};
#[derive(Default)]
pub(super) struct TriggerControl {
    pub disabled: StateCell<bool>,
    pub focused: StateCell<bool>,
    pub hovered: StateCell<bool>,
    reading: StateCell<ItemReading>,
}
impl TriggerControl {
    pub fn install(
        &self,
        ctx: &mut BuildContext,
        button: &mut Rect,
        item: &AccordionItemContext,
        own_disabled: Option<&StateCell<bool>>,
        inherited_disabled: &StateCell<bool>,
        bindings: &Bindings,
    ) -> Result<StateCell<bool>> {
        self.reading.set_if_changed(item.reading()?);
        let reading = item.clone();
        let output = self.reading.clone();
        let report = ctx.error_reporter();
        bindings.watch(&item.changes()?, move |_| match reading.reading() {
            Ok(value) => {
                output.set_if_changed(value);
                report.clear();
            }
            Err(error) => report.report(error),
        });
        let own = own_disabled.cloned().unwrap_or_default();
        let state = self.reading.clone();
        let unavailable = own.clone();
        let disabled = bindings.cell([state.dependency(), own.dependency()], move || {
            state.get_val().disabled || unavailable.get_val()
        });
        let output = self.disabled.clone();
        let hovered = self.hovered.clone();
        bindings.watch(disabled.as_state(), move |value| {
            output.set_if_changed(value);
            if value {
                hovered.set_if_changed(false);
            }
        });
        // Semantic disability leaves native focus/events enabled; the outer Widget owns the
        // complete pointer-subtree guard and this activation checks its live transaction lease.
        button
            .activation_keys(ActivationKeys::EnterAndSpace)
            .semantic_disabled(&self.disabled);
        // Base's authored aria-disabled keeps the native button focusable. Only HTML
        // FieldSet ancestry disables this button; never feed it back into Item/Root state.
        let handle = button.interaction_handle();
        bindings.watch(inherited_disabled, move |value| handle.set_enabled(!value));
        let state = self.reading.clone();
        let open = bindings.cell([state.dependency()], move || state.get_val().open);
        // This disclosure handles platform expand/collapse through its activation transaction.
        button.semantic_expandable(&open);
        let state = self.reading.clone();
        let targets = bindings.value([state.dependency()], move || {
            let reading = state.get_val();
            if reading.open {
                reading.panel.into_iter().collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        });
        button.semantic_controls(&targets);
        item.register_part(true, button.id(), bindings)?;
        let hover = self.hovered.clone();
        button.on_hovered(ctx, move |_| {
            hover.set_if_changed(true);
            Ok(())
        });
        let hover = self.hovered.clone();
        button.on_hovered_out(ctx, move |_| {
            hover.set_if_changed(false);
            Ok(())
        });
        let focus = self.focused.clone();
        button.on_focused(ctx, move |e| {
            focus.set_if_changed(e.event.focus_visible);
            Ok(())
        });
        let focus = self.focused.clone();
        button.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let lease = Rc::new(Cell::new(true));
        let retire = lease.clone();
        bindings.on_retire(move || retire.set(false));
        let context = item.clone();
        let id = button.id();
        let inherited_disabled = inherited_disabled.clone();
        button.on_activated(ctx, move |event| {
            if inherited_disabled.get_val() {
                return Ok(());
            }
            context.activate(id, event.event.source, || lease.get() && !own.get_val())?;
            Ok(())
        });
        Ok(open.as_state().clone())
    }
}
