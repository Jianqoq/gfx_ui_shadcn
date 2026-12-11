//! Focus, dismissal and completion belong to logical open state, independently of retained layout.
use super::{SelectContext, SelectFinalFocus};
use crate::select::{
    SelectFocusInteraction, SelectFocusTarget, final_focus::CloseFocus, model::Model,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    ids::ElementId,
    input::ElementState,
    interaction::component_event::{DismissSource, FocusOrigin},
    scene::{
        event_ctx::DismissScopeOptions,
        focus_scope::{FocusScopeInitialFocus, FocusScopeOptions, FocusScopeReturnFocus},
    },
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};
pub(super) struct Lifecycle<T: Clone + PartialEq + 'static> {
    context: SelectContext<T>,
    popup: ElementId,
    ready: StateCell<bool>,
    scope: Cell<Option<FocusScopeOptions>>,
    suspended: Cell<bool>,
    dismiss: Cell<Option<DismissScopeOptions>>,
    had_open: Cell<bool>,
    last_focus: Cell<Option<ElementId>>,
    reported: Cell<Option<bool>>,
    reporter: gfx_ui::errors::FrameErrorReporter,
}
impl<T: Clone + PartialEq + 'static> Lifecycle<T> {
    pub fn new(
        ctx: &mut BuildContext,
        popup: &mut Rect,
        context: SelectContext<T>,
        ready: StateCell<bool>,
    ) -> anyhow::Result<Rc<Self>> {
        popup.interaction_handle().set_focus_target(true);
        popup.interaction_handle().set_tab_stop(false);
        let result = Rc::new(Self {
            context,
            popup: popup.id(),
            ready,
            scope: Cell::new(None),
            suspended: Cell::new(false),
            dismiss: Cell::new(None),
            had_open: Cell::new(false),
            last_focus: Cell::new(None),
            reported: Cell::new(None),
            reporter: ctx.error_reporter(),
        });
        let l = Rc::downgrade(&result);
        popup.on_dismiss_requested(ctx, move |e| {
            let Some(l) = l.upgrade() else { return Ok(()) };
            let Ok(m) = l.context.model() else {
                return Ok(());
            };
            if !m.view().open.get_val() {
                return Ok(());
            }
            use crate::select::SelectChangeReason;
            let (reason, focus) = match e.event.source {
                DismissSource::Escape => (
                    SelectChangeReason::EscapeKey,
                    CloseFocus::new(Some(SelectFocusInteraction::Keyboard)),
                ),
                DismissSource::FocusOut { origin } => {
                    // The official Portal guards close keyboard exits; an ordinary scripted
                    // focus move out of the floating subtree only ends its typeahead session.
                    if !matches!(origin, FocusOrigin::KeyboardNavigation { .. })
                        || e.focused_element() == m.trigger_id()
                    {
                        return Ok(());
                    }
                    m.reset_typing();
                    (
                        SelectChangeReason::FocusOut,
                        CloseFocus {
                            interaction: Some(SelectFocusInteraction::Keyboard),
                            forward_tab: true,
                        },
                    )
                }
                _ => (
                    SelectChangeReason::OutsidePress,
                    CloseFocus::new(Some(SelectFocusInteraction::Pointer(e.pointer().device()))),
                ),
            };
            m.request_open_with_focus(false, reason, None, Some(focus))?;
            Ok(())
        });
        let c = result.context.clone();
        popup.on_focused(ctx, move |event| {
            if let Ok(model) = c.model() {
                model.popup_focused(event.event.focus_visible);
            }
            Ok(())
        });
        let c = result.context.clone();
        popup.on_blurred(ctx, move |e| {
            if let Ok(m) = c.model() {
                m.view().popup_focus_visible.set_if_changed(false);
                let next = e.focused_element();
                m.blur_to(&e.build_context()?, next);
            }
            Ok(())
        });
        let c = result.context.clone();
        let popup_id = popup.id();
        popup.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state == ElementState::Pressed
                && e.focused_element() == Some(popup_id)
                && let Ok(model) = c.model()
            {
                model.handle_list_key(e, modifiers, None)?;
            }
            Ok(())
        });
        let l = Rc::downgrade(&result);
        ctx.on_unmount(popup.id(), move |ctx| {
            if let Some(l) = l.upgrade() {
                ctx.deactivate_dismiss_scope(l.popup);
                ctx.deactivate_focus_scope(l.popup);
            }
            Ok(())
        })?;
        Ok(result)
    }
    pub fn sync(
        &self,
        ctx: &mut BuildContext,
        progress: f32,
        final_focus: &SelectFinalFocus,
    ) -> anyhow::Result<()> {
        let model = self.context.model().ok();
        let open = model.as_ref().is_some_and(|m| m.view().open.get_val()) && self.ready.get_val();
        if open {
            let m = model.unwrap();
            let trigger = m.trigger_id();
            let modal = m.view().modal.get_val();
            let options = FocusScopeOptions {
                trap_focus: false,
                restrict_focus_requests: false,
                block_background_pointer: modal,
                pointer_passthrough: trigger,
                isolate_semantics: false,
                initial_focus: m
                    .entry_target()
                    .filter(|&id| m.is_item_visible(ctx.tree, id))
                    .map(FocusScopeInitialFocus::Target)
                    .unwrap_or(FocusScopeInitialFocus::FirstTabbable),
                tab_anchor: trigger,
                return_focus: trigger
                    .map(FocusScopeReturnFocus::Target)
                    .unwrap_or(FocusScopeReturnFocus::Previous),
                dismiss_on_escape: true,
                dismiss_on_focus_out: true,
            };
            // Initial target is a one-shot policy. Highlight changes never reactivate an existing scope.
            let changed = self.scope.get().is_none_or(|old| {
                old.block_background_pointer != modal || old.pointer_passthrough != trigger
            });
            if (changed || self.suspended.get())
                && ctx.activate_focus_scope_with_options(self.popup, options)
            {
                self.scope.set(Some(options));
                self.suspended.set(false);
            }
            let dismiss = DismissScopeOptions {
                consume_outside_pointer: modal,
                restore_focus: false,
                ..Default::default()
            };
            if self.dismiss.get() != Some(dismiss)
                && ctx.activate_dismiss_scope(self.popup, dismiss)
            {
                ctx.set_dismiss_scope_pointer_targets(self.popup, trigger);
                self.dismiss.set(Some(dismiss));
            }
            self.had_open.set(true);
        } else {
            if self.dismiss.take().is_some() {
                ctx.deactivate_dismiss_scope(self.popup);
            }
            if self.scope.get().is_some() && !self.suspended.replace(true) {
                let trigger = model.as_ref().and_then(|m| m.trigger_id());
                let focused = ctx.focused_element();
                let inside = focused.is_some_and(|id| {
                    ctx.tree
                        .node(id)
                        .is_ok_and(|n| n.ancestors().any(|n| n.id() == self.popup))
                });
                let target = if !matches!(final_focus, SelectFinalFocus::Auto)
                    || focused.is_some() && !inside && focused != trigger
                {
                    FocusScopeReturnFocus::None
                } else {
                    trigger
                        .map(FocusScopeReturnFocus::Target)
                        .unwrap_or(FocusScopeReturnFocus::Previous)
                };
                ctx.suspend_focus_scope(self.popup, target);
            }
            if progress == 0. && self.scope.take().is_some() {
                if !matches!(final_focus, SelectFinalFocus::Auto)
                    && let Some(model) = model.filter(|model| !model.view().open.get_val())
                {
                    self.resolve_final_focus(ctx, &model, final_focus)?;
                }
                ctx.deactivate_focus_scope(self.popup);
            }
        }
        Ok(())
    }
    fn resolve_final_focus(
        &self,
        ctx: &mut BuildContext,
        model: &Model<T>,
        final_focus: &SelectFinalFocus,
    ) -> anyhow::Result<()> {
        let state = model.state()?;
        let revision = state.open.revision();
        let generation = model.generation();
        let close = model.close_focus();
        let target = final_focus.resolve(close.interaction);
        // A resolver can publish a new open state or replace the Root. Forward Tab
        // still calls the resolver, then preserves its already chosen destination.
        if close.forward_tab
            || self.context.model().is_err()
            || model.generation() != generation
            || state.open.revision() != revision
        {
            return Ok(());
        }
        let target = match target {
            SelectFocusTarget::Preserve => FocusScopeReturnFocus::None,
            SelectFocusTarget::Target(id) if ctx.tree.has_node(id) => {
                FocusScopeReturnFocus::Target(id)
            }
            _ => model
                .trigger_id()
                .map(FocusScopeReturnFocus::Target)
                .unwrap_or(FocusScopeReturnFocus::Previous),
        };
        ctx.suspend_focus_scope(self.popup, target);
        Ok(())
    }
    pub fn recover_focus(&self, ctx: &BuildContext) -> Option<(ElementId, bool)> {
        let model = self.context.model().ok()?;
        if !model.view().open.get_val() || !self.ready.get_val() {
            self.last_focus.set(None);
            return None;
        }
        let current = ctx.focused_element();
        let inside = current.filter(|id| {
            ctx.tree
                .node(*id)
                .is_ok_and(|node| node.ancestors().any(|node| node.id() == self.popup))
        });
        let previous = self.last_focus.replace(inside);
        // A focused node can lose browser focus when hidden without leaving the collection.
        // Never seize focus from a live outside owner or replay entry on a visibility change.
        let lost = inside.is_some_and(|id| !model.is_item_visible(ctx.tree, id))
            || current.is_none() && previous.is_some_and(|id| !model.is_item_visible(ctx.tree, id));
        if lost {
            Some((
                model
                    .entry_target()
                    .filter(|&id| model.is_item_visible(ctx.tree, id))
                    .unwrap_or(self.popup),
                model.focus_visibility(),
            ))
        } else {
            None
        }
    }
    pub fn sample(&self, progress: f32) {
        let Ok(model) = self.context.model() else {
            return;
        };
        let open = model.view().open.get_val();
        let ready = self.ready.get_val();
        model.sample_popup_phase(self.popup, ready, progress);
        let completed =
            (open && ready && progress == 1.) || (!open && self.had_open.get() && progress == 0.);
        if completed
            && self.reported.replace(Some(open)) != Some(open)
            && let Err(error) = model.complete(open)
        {
            self.reporter.report(error);
        }
    }
}
