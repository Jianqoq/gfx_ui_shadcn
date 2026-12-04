//! The popup keeps its native focus and dismissal ownership through presentation changes.

use super::{
    super::{
        ComboboxFocusInteraction, ComboboxFocusTarget, ComboboxPopupFocus, ComboboxState,
        model::{Model, PopupExit},
    },
    animation::Phase,
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    scene::event_ctx::{
        DismissScopeOptions, FocusScopeInitialFocus, FocusScopeOptions, FocusScopeReturnFocus,
    },
};

#[derive(Default)]
pub(super) struct Lifecycle {
    had_open: bool,
    completed_open: bool,
    initial_focus: ComboboxPopupFocus,
    final_focus: ComboboxPopupFocus,
    entry: Option<FocusScopeInitialFocus>,
    focus: Option<FocusScopeOptions>,
    suspended: bool,
    dismiss: Option<DismissScopeOptions>,
    peers: Option<[Option<ElementId>; 3]>,
}

impl Lifecycle {
    pub fn set_focus(&mut self, initial: ComboboxPopupFocus, final_focus: ComboboxPopupFocus) {
        self.initial_focus = initial;
        self.final_focus = final_focus;
    }

    pub fn reset(&mut self, ctx: &mut BuildContext, popup: ElementId) {
        self.stop_dismissal(ctx, popup);
        self.stop_focus(ctx, popup);
        self.entry = None;
        self.had_open = false;
        self.completed_open = false;
    }

    pub fn sync<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        popup: ElementId,
        model: &Model<T>,
        phase: Phase,
        positioned: bool,
    ) -> anyhow::Result<()> {
        let open = model.0.view.open.get_val();
        if open {
            let config = model.config()?;
            if !self.activate_focus(ctx, popup, model, &config.state) {
                return Ok(());
            }
            self.activate_dismissal(ctx, popup, model, config.state.modal.get_val());
            self.had_open = true;
            if phase == Phase::Open && positioned && !self.completed_open {
                self.completed_open = true;
                model.finish_popup(true)?;
            }
            return Ok(());
        }

        self.stop_dismissal(ctx, popup);
        self.entry = None;
        self.completed_open = false;
        if self.final_focus.is_default() {
            self.stop_focus(ctx, popup);
        } else {
            model.clear_focus_intent(false);
            if self.focus.is_some() && !self.suspended {
                self.suspended = ctx.suspend_focus_scope(popup, FocusScopeReturnFocus::None);
            }
        }
        if phase == Phase::Hidden && self.had_open {
            self.had_open = false;
            let generation = model.generation();
            if model.0.view.exit.get_val() == PopupExit::Automatic {
                model.finish_popup(false)?;
            }
            // The popup's lifetime owns the final resolver. A focus scope may be
            // unavailable to the host when an instant or hidden popup is released.
            if !self.final_focus.is_default() && model.valid(generation) {
                self.release_focus(ctx, popup, model)?;
            }
        }
        Ok(())
    }

    fn activate_focus<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        popup: ElementId,
        model: &Model<T>,
        state: &ComboboxState<T>,
    ) -> bool {
        let portal_editor = model.0.input_inside_popup.get_val();
        if !portal_editor && self.initial_focus.is_default() && self.final_focus.is_default() {
            self.stop_focus(ctx, popup);
            return true;
        }

        let initial_focus = if let Some(entry) = self.entry {
            entry
        } else if self.initial_focus.is_default() {
            FocusScopeInitialFocus::Preserve
        } else {
            let generation = model.generation();
            let revision = state.open.revision();
            let interaction = model.focus_interaction(state);
            let result = self.initial_focus.resolve(interaction);
            if !model.valid(generation) || state.open.revision() != revision {
                return false;
            }
            model.clear_focus_intent(true);
            let entry = match result {
                ComboboxFocusTarget::Preserve => FocusScopeInitialFocus::Preserve,
                ComboboxFocusTarget::Target(id) => {
                    if !focus_inside(ctx, popup) {
                        model.queue_popup_focus(
                            Some(id),
                            ctx.focused_element(),
                            interaction != Some(ComboboxFocusInteraction::Mouse),
                        );
                    }
                    FocusScopeInitialFocus::Preserve
                }
                ComboboxFocusTarget::Auto if portal_editor || model.0.input.get().is_some() => {
                    // The editor becomes focusable after popup layout. A scope
                    // entry before that falls back to another tabbable child.
                    if !focus_inside(ctx, popup) {
                        model.queue_popup_focus(
                            None,
                            ctx.focused_element(),
                            interaction != Some(ComboboxFocusInteraction::Mouse),
                        );
                    }
                    FocusScopeInitialFocus::Preserve
                }
                ComboboxFocusTarget::Auto => FocusScopeInitialFocus::FirstTabbable,
            };
            self.entry = Some(entry);
            entry
        };

        let trigger = model.0.trigger.get();
        let options = FocusScopeOptions {
            trap_focus: false,
            restrict_focus_requests: false,
            block_background_pointer: portal_editor && state.modal.get_val(),
            pointer_passthrough: trigger,
            isolate_semantics: false,
            initial_focus,
            tab_anchor: trigger.filter(|_| portal_editor),
            return_focus: FocusScopeReturnFocus::None,
            dismiss_on_escape: true,
            dismiss_on_focus_out: portal_editor,
        };
        if (self.focus != Some(options) || self.suspended)
            && ctx.activate_focus_scope_with_options(popup, options)
        {
            self.focus = Some(options);
            self.suspended = false;
        }
        true
    }

    fn release_focus<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        popup: ElementId,
        model: &Model<T>,
    ) -> anyhow::Result<()> {
        let state = model.config()?.state;
        if state.open.get_val() {
            return Ok(());
        }
        let generation = model.generation();
        let revision = state.open.revision();
        let decision = self.final_focus.resolve(model.focus_interaction(&state));
        if !model.valid(generation) || state.open.revision() != revision {
            return Ok(());
        }

        let trigger = model.0.trigger.get();
        let focused_outside = ctx
            .focused_element()
            .is_some_and(|id| Some(id) != trigger && !focus_inside(ctx, popup));
        let default = if focused_outside && !self.final_focus.overrides_external_focus() {
            FocusScopeReturnFocus::None
        } else {
            trigger
                .map(FocusScopeReturnFocus::Target)
                .unwrap_or(FocusScopeReturnFocus::Previous)
        };
        let target = match decision {
            ComboboxFocusTarget::Preserve => FocusScopeReturnFocus::None,
            ComboboxFocusTarget::Target(id) if ctx.tree.has_node(id) => {
                FocusScopeReturnFocus::Target(id)
            }
            _ => default,
        };
        ctx.suspend_focus_scope(popup, target);
        self.stop_focus(ctx, popup);
        Ok(())
    }

    fn stop_focus(&mut self, ctx: &mut BuildContext, popup: ElementId) {
        if self.focus.take().is_some() {
            ctx.deactivate_focus_scope(popup);
        }
        self.suspended = false;
    }

    fn activate_dismissal<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        popup: ElementId,
        model: &Model<T>,
        modal: bool,
    ) {
        let options = DismissScopeOptions {
            consume_outside_pointer: modal,
            restore_focus: false,
            ..Default::default()
        };
        if self.dismiss != Some(options) && ctx.activate_dismiss_scope(popup, options) {
            self.dismiss = Some(options);
            self.peers = None;
        }
        // The disclosure sits beside the editor. Its press is internal to the Combobox.
        let peers = [
            model.0.input.get(),
            model.0.trigger.get(),
            model.0.input_disclosure.get(),
        ];
        if self.dismiss.is_some() && self.peers != Some(peers) {
            ctx.set_dismiss_scope_pointer_targets(popup, peers.into_iter().flatten());
            self.peers = Some(peers);
        }
    }

    fn stop_dismissal(&mut self, ctx: &mut BuildContext, popup: ElementId) {
        if self.dismiss.take().is_some() {
            ctx.deactivate_dismiss_scope(popup);
        }
        self.peers = None;
    }
}

fn focus_inside(ctx: &BuildContext, popup: ElementId) -> bool {
    ctx.focused_element().is_some_and(|id| {
        ctx.tree
            .node(id)
            .is_ok_and(|node| node.ancestors().any(|ancestor| ancestor.id() == popup))
    })
}
