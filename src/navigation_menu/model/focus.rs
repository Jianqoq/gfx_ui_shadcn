//! Native sequential order follows the active trigger and shares one nonmodal dismiss scope.
use super::{
    ActivationSource, MemberKind, Model, NavigationMenuChangeEvent, Orientation, Reason, Request,
};
use crate::direction::Direction;
use crate::navigation_menu::hierarchy::Root;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    input::{ElementState, Key, NamedKey},
    interaction::component_event::{Activated, Blurred, DismissRequested, DismissSource},
    scene::{
        event_ctx::{DismissPointerEvent, DismissScopeOptions, EventCtx},
        focus_scope::{FocusScopeInitialFocus, FocusScopeOptions, FocusScopeReturnFocus},
        scene_ctx::SceneCtx,
    },
};
use std::cell::Cell;

#[derive(Clone, Copy)]
pub(super) enum Intent {
    Enter(ElementId, bool),
    Restore(ElementId, bool),
}

#[derive(Default)]
pub(super) struct Focus {
    pub intent: Cell<Option<Intent>>,
    scope: Cell<Option<ElementId>>,
}

pub(super) struct DeferredEntry<T> {
    trigger: ElementId,
    before: Option<T>,
    value: T,
}

fn contains(ctx: &BuildContext, root: ElementId, target: ElementId) -> bool {
    ctx.tree
        .node(target)
        .is_ok_and(|n| n.ancestors().any(|node| node.id() == root))
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn sync_focus_scope(&self, ctx: &mut BuildContext, active: Option<ElementId>) {
        let active = active.filter(|_| self.bounds.get_val().is_some());
        if self.focus.scope.get() == active {
            return;
        }
        if let Some(trigger) = active {
            let focus = FocusScopeOptions {
                trap_focus: false,
                restrict_focus_requests: false,
                block_background_pointer: false,
                pointer_passthrough: None,
                isolate_semantics: false,
                initial_focus: FocusScopeInitialFocus::Preserve,
                tab_anchor: Some(trigger),
                return_focus: FocusScopeReturnFocus::None,
                dismiss_on_escape: false,
                dismiss_on_focus_out: false,
            };
            let dismiss = DismissScopeOptions {
                restore_focus: false,
                consume_outside_pointer: false,
                outside_pointer_event: DismissPointerEvent::Click,
                ..DismissScopeOptions::default()
            };
            if ctx.activate_focus_scope_with_options(self.popup, focus)
                && ctx.activate_dismiss_scope(self.popup, dismiss)
            {
                ctx.set_dismiss_scope_pointer_targets(self.popup, [self.root]);
                self.focus.scope.set(active);
            }
        } else {
            ctx.deactivate_dismiss_scope(self.popup);
            ctx.deactivate_focus_scope(self.popup);
            self.focus.scope.set(None);
        }
    }

    fn request_keyboard_entry(
        &self,
        trigger: ElementId,
        value: &T,
        reason: Reason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<()> {
        let state = self.config()?.state;
        let before = state.controlled.then(|| state.value.get_ref().clone());
        let mut event = NavigationMenuChangeEvent::new(reason, Some(trigger), source);
        match self.request_change(Some(value.clone()), &mut event)? {
            Request::Committed => {
                self.focus.intent.set(Some(Intent::Enter(trigger, true)));
                self.invalidate();
            }
            Request::Pending => {
                // An accepted controlled proposal can commit in a later transaction.
                // The trigger that issued it owns the corresponding popup entry.
                if let Some(before) = before
                    && *state.value.get_ref() == before
                {
                    self.deferred_entry.replace(Some(DeferredEntry {
                        trigger,
                        before,
                        value: value.clone(),
                    }));
                }
            }
            Request::Rejected => {}
        }
        Ok(())
    }

    fn resolve_deferred_entry(&self) -> anyhow::Result<()> {
        let mut slot = self.deferred_entry.borrow_mut();
        let Some(entry) = slot.as_ref() else {
            return Ok(());
        };
        let trigger_matches = self.member(entry.trigger).is_some_and(
            |member| matches!(&member.kind, MemberKind::Trigger(value) if *value == entry.value),
        );
        if !trigger_matches {
            slot.take();
            return Ok(());
        }
        let state = self.config()?.state;
        let current = state.value.get_ref();
        if current.as_ref() == Some(&entry.value) {
            self.focus
                .intent
                .set(Some(Intent::Enter(entry.trigger, true)));
            slot.take();
        } else if *current != entry.before {
            slot.take();
        }
        Ok(())
    }

    pub fn flush_focus(&self, ctx: &mut SceneCtx) -> anyhow::Result<()> {
        self.resolve_deferred_entry()?;
        match self.focus.intent.get() {
            Some(Intent::Enter(trigger, visible)) => {
                if self.active_trigger.get_val() != Some(trigger) {
                    let config = self.config()?;
                    let current = config.state.value.get_ref();
                    let pending = self.member(trigger).is_some_and(|member| {
                        matches!(&member.kind, MemberKind::Trigger(value) if current.as_ref() == Some(value))
                    });
                    if !pending {
                        self.focus.intent.set(None);
                    }
                    return Ok(());
                }
                let Some(panel) = self.active_panel.get_val() else {
                    return Ok(());
                };
                if self.bounds.get_val().is_none() {
                    return Ok(());
                }
                let target = match self.hierarchy.upgrade() {
                    Some(hierarchy) => hierarchy
                        .ordered_actions(&ctx.build_context(), panel, None)?
                        .first()
                        .copied(),
                    None => None,
                };
                if let Some(target) = target {
                    if ctx.request_focus(target, visible) {
                        self.focus.intent.set(None);
                    }
                } else {
                    self.focus.intent.set(None);
                }
            }
            Some(Intent::Restore(trigger, visible)) => {
                self.focus.intent.set(None);
                ctx.request_focus(trigger, visible);
            }
            None => {}
        }
        Ok(())
    }

    pub(super) fn focus_switch(
        &self,
        ctx: &BuildContext,
        previous: Option<ElementId>,
        next: Option<ElementId>,
    ) {
        let old_panel = self.active_panel.get_val();
        if let Some((previous, next)) = previous.zip(next).filter(|(a, b)| a != b)
            && self.focus.intent.get().is_none()
            && let Some(focused) = ctx.focused_element()
            && (focused == previous || old_panel.is_some_and(|p| contains(ctx, p, focused)))
        {
            self.focus.intent.set(Some(Intent::Enter(next, false)));
        }
    }

    pub fn activate_trigger(
        &self,
        id: ElementId,
        event: &mut EventCtx<Activated>,
    ) -> anyhow::Result<()> {
        let Some(member) = self.member(id).filter(|entry| !entry.disabled.get_val()) else {
            return Ok(());
        };
        let MemberKind::Trigger(key) = &member.kind else {
            return Ok(());
        };
        let active = self.config()?.state.value.get_ref().as_ref() == Some(key);
        if active && self.protect_hover_click(event.event.source) {
            return Ok(());
        }
        let source = Some(event.event.source);
        if !active && source == Some(ActivationSource::Keyboard) {
            self.request_keyboard_entry(id, key, Reason::TriggerPress, source)?;
        } else {
            self.request(
                (!active).then(|| key.clone()),
                Reason::TriggerPress,
                Some(id),
                source,
            )?;
        }
        Ok(())
    }

    pub fn keyboard(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        key: &Key,
        state: ElementState,
        trigger_direction: Option<Direction>,
    ) -> anyhow::Result<Option<ElementId>> {
        let Key::Named(key) = key else {
            return Ok(None);
        };
        if state != ElementState::Pressed {
            return Ok(None);
        }
        let Some(member) = self.member(id) else {
            return Ok(None);
        };
        let fallback = self.direction.source().get_val();
        let orientation = self.orientation.get_val();
        let hierarchy = self.hierarchy.upgrade().expect("live menu has a hierarchy");
        let enter = match (orientation, trigger_direction.unwrap_or(fallback)) {
            (Orientation::Horizontal, _) => NamedKey::ArrowDown,
            (Orientation::Vertical, Direction::Ltr) => NamedKey::ArrowRight,
            (Orientation::Vertical, Direction::Rtl) => NamedKey::ArrowLeft,
        };
        if *key == enter
            && hierarchy.parent(ctx, self.root).is_none()
            && let MemberKind::Trigger(value) = &member.kind
            && !member.disabled.get_val()
        {
            self.request_keyboard_entry(id, value, Reason::ListNavigation, None)?;
            return Ok(None);
        }
        let panel = member.content();
        let group = hierarchy.keyboard_group(ctx, id);
        let (dir, axis) = group.map_or(
            (fallback, panel.is_none().then_some(orientation)),
            |(_, direction, orientation)| (direction, orientation),
        );
        let forward = match *key {
            NamedKey::ArrowRight if axis != Some(Orientation::Vertical) => {
                Some(dir == Direction::Ltr)
            }
            NamedKey::ArrowLeft if axis != Some(Orientation::Vertical) => {
                Some(dir == Direction::Rtl)
            }
            NamedKey::ArrowDown if axis != Some(Orientation::Horizontal) => Some(true),
            NamedKey::ArrowUp if axis != Some(Orientation::Horizontal) => Some(false),
            _ => None,
        };
        let Some(forward) = forward else {
            return Ok(None);
        };
        let order = if let Some((owner, _, _)) = group {
            hierarchy.ordered_actions(ctx, owner, Some(id))?
        } else {
            self.refresh_order(ctx)?;
            self.entries
                .borrow()
                .order
                .iter()
                .filter(|entry| {
                    entry.content() == panel
                        && (entry.id == id || !entry.disabled.get_val())
                        && ctx.tree.node(entry.id).is_ok_and(|node| node.is_visible())
                })
                .map(|entry| entry.id)
                .collect()
        };
        let Some(index) = order.iter().position(|&action| action == id) else {
            return Ok(None);
        };
        let next = if forward {
            order.get(index + 1)
        } else {
            index.checked_sub(1).and_then(|prev| order.get(prev))
        };
        Ok(next.copied())
    }

    pub fn blur(&self, event: &mut EventCtx<Blurred>) -> anyhow::Result<()> {
        if self.active_panel.get_val().is_some()
            && let Some(focused) = event.focused_element()
            && !contains(&event.build_context()?, self.root, focused)
        {
            self.request(None, Reason::FocusOut, None, None)?;
        }
        Ok(())
    }

    pub fn dismiss(&self, event: &mut EventCtx<DismissRequested>) -> anyhow::Result<()> {
        let reason = match event.event.source {
            DismissSource::Escape => Reason::EscapeKey,
            DismissSource::OutsidePointer | DismissSource::Backdrop => Reason::OutsidePress,
            DismissSource::FocusOut { .. } => Reason::FocusOut,
            _ => return Ok(()),
        };
        let trigger = self.active_trigger.get_val();
        let restore = reason == Reason::EscapeKey && self.focus_was_in_popup(event)?;
        if self.request(None, reason, trigger, None)?
            && restore
            && let Some(trigger) = trigger
        {
            self.focus.intent.set(Some(Intent::Restore(trigger, true)));
        }
        Ok(())
    }

    fn focus_was_in_popup<E>(&self, event: &mut EventCtx<E>) -> anyhow::Result<bool> {
        Ok(match event.focused_element() {
            Some(id) => contains(&event.build_context()?, self.popup, id),
            None => true,
        })
    }

    pub fn close_from_link(&self, event: &mut EventCtx<Activated>) -> anyhow::Result<()> {
        let mut change = NavigationMenuChangeEvent::new(
            Reason::LinkPress,
            self.active_trigger.get_val(),
            Some(event.event.source),
        );
        let focused = event.focused_element();
        self.close_link(&event.build_context()?, focused, &mut change)?;
        Ok(())
    }
}

impl<T: Clone + PartialEq + 'static> Root for Model<T> {
    fn orientation(&self) -> Orientation {
        self.orientation.get_val()
    }

    fn close_link(
        &self,
        ctx: &BuildContext,
        focused: Option<ElementId>,
        change: &mut NavigationMenuChangeEvent,
    ) -> anyhow::Result<bool> {
        let trigger = self.active_trigger.get_val();
        let restore = focused.is_none_or(|id| contains(ctx, self.popup, id));
        let request = self.request_change(None, change)?;
        if request == Request::Rejected {
            return Ok(false);
        }
        // The same cancelable link request reaches the enclosing root even when this
        // controlled root's accepted change will be committed by its host later.
        if let Some(parent) = self
            .hierarchy
            .upgrade()
            .and_then(|h| h.parent(ctx, self.root))
            && parent.close_link(ctx, focused, change)?
        {
            return Ok(true);
        }
        if request == Request::Committed
            && restore
            && let Some(trigger) = trigger
        {
            let visible = change.source == Some(super::ActivationSource::Keyboard);
            self.focus
                .intent
                .set(Some(Intent::Restore(trigger, visible)));
            return Ok(true);
        }
        Ok(false)
    }
}
