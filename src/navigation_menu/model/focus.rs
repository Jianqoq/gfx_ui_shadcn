//! Native sequential order follows the active trigger and shares one nonmodal dismiss scope.
use super::{MemberKind, Model, Orientation, Reason};
use crate::direction::Direction;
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

    pub fn flush_focus(&self, ctx: &mut SceneCtx) -> anyhow::Result<()> {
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
                let target = self
                    .entries
                    .borrow()
                    .order
                    .iter()
                    .find(|entry| {
                        entry.content() == Some(panel)
                            && !entry.disabled.get_val()
                            && ctx.tree.node(entry.id).is_ok_and(|node| node.is_visible())
                    })
                    .map(|entry| entry.id);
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
        let next = (!active).then(|| key.clone());
        let source = event.event.source;
        if self.request(next, Reason::TriggerPress, Some(id), Some(source))?
            && !active
            && matches!(source, super::ActivationSource::Keyboard)
        {
            self.focus.intent.set(Some(Intent::Enter(id, true)));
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
        let enter = match (orientation, trigger_direction.unwrap_or(fallback)) {
            (Orientation::Horizontal, _) => NamedKey::ArrowDown,
            (Orientation::Vertical, Direction::Ltr) => NamedKey::ArrowRight,
            (Orientation::Vertical, Direction::Rtl) => NamedKey::ArrowLeft,
        };
        if *key == enter
            && let MemberKind::Trigger(value) = &member.kind
            && !member.disabled.get_val()
        {
            if self.request(Some(value.clone()), Reason::ListNavigation, Some(id), None)? {
                self.focus.intent.set(Some(Intent::Enter(id, true)));
                self.invalidate();
            }
            return Ok(None);
        }
        let panel = member.content();
        let group = member.group.get_val();
        let dir = group.map_or(fallback, |group| group.direction);
        let group_owner = group.map(|group| group.owner);
        let forward = match *key {
            NamedKey::ArrowRight if panel.is_some() || orientation == Orientation::Horizontal => {
                Some(dir == Direction::Ltr)
            }
            NamedKey::ArrowLeft if panel.is_some() || orientation == Orientation::Horizontal => {
                Some(dir == Direction::Rtl)
            }
            NamedKey::ArrowDown if panel.is_some() || orientation == Orientation::Vertical => {
                Some(true)
            }
            NamedKey::ArrowUp if panel.is_some() || orientation == Orientation::Vertical => {
                Some(false)
            }
            _ => None,
        };
        let Some(forward) = forward else {
            return Ok(None);
        };
        self.refresh_order(ctx)?;
        let entries = self.entries.borrow();
        let candidates = |entry: &&std::rc::Rc<super::Member<T>>| {
            entry.content() == panel
                && entry.group.get_val().map(|group| group.owner) == group_owner
                && !entry.disabled.get_val()
                && ctx.tree.node(entry.id).is_ok_and(|node| node.is_visible())
        };
        let Some(index) = entries.order.iter().position(|entry| entry.id == id) else {
            return Ok(None);
        };
        let next = if forward {
            entries.order[index + 1..].iter().find(candidates)
        } else {
            entries.order[..index].iter().rev().find(candidates)
        };
        Ok(next.map(|entry| entry.id))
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
        let trigger = self.active_trigger.get_val();
        let restore = self.focus_was_in_popup(event)?;
        let source = event.event.source;
        if self.request(None, Reason::LinkPress, trigger, Some(source))?
            && restore
            && let Some(trigger) = trigger
        {
            self.focus.intent.set(Some(Intent::Restore(
                trigger,
                matches!(source, super::ActivationSource::Keyboard),
            )));
        }
        Ok(())
    }
}
