//! Route the keyboard context action from the focused descendant to its nearest region.
use super::Region;
use crate::bindings::Bindings;
use gfx_ui::{
    Command, Shortcut,
    build::{BuildContext, SceneInfo, Widget},
    ids::ElementId,
    input::{Key, NamedKey},
    interaction::component_event::ActivationSource,
    lib::peniko::kurbo::Rect,
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Keyboard {
    enabled: StateCell<bool>,
    target: Rc<Cell<Option<ElementId>>>,
}

impl Keyboard {
    pub(super) fn register(ctx: &mut BuildContext, owner: ElementId) -> anyhow::Result<Self> {
        let enabled = StateCell::new(false);
        let target = Rc::new(Cell::new(None));
        let pending = target.clone();
        // Raw key handlers run only on the focused node. A scoped fallback also
        // reaches children, while giving authored shortcuts and nested regions priority.
        let command = Command::new("context-menu.open", "Open context menu", move |event| {
            if let Some(id) = event.focused_element() {
                pending.set(Some(id));
                event.request_redraw();
            }
            Ok(())
        })
        .with_enabled_state(&enabled)
        .shortcut(Shortcut::new(Key::Named(NamedKey::ContextMenu)))
        .shortcut(Shortcut::new(Key::Named(NamedKey::F10)).shift());
        ctx.register_fallback_command(owner, &command)?;
        Ok(Self { enabled, target })
    }

    pub(super) fn bind(&self, bindings: &Bindings, disabled: &StateCell<bool>) {
        let enabled = self.enabled.clone();
        let pending = self.target.clone();
        bindings.watch(disabled, move |disabled| {
            if disabled {
                pending.set(None);
            }
            enabled.set_if_changed(!disabled);
        });
        let enabled = self.enabled.clone();
        let pending = self.target.clone();
        bindings.on_retire(move || {
            enabled.set_if_changed(false);
            pending.set(None);
        });
    }

    pub(super) fn cancel(&self) {
        self.target.set(None);
    }

    pub(super) fn layout(
        &self,
        ctx: &mut SceneCtx,
        region: &Region,
        surface: &mut impl Widget,
    ) -> gfx_ui::errors::Result<SceneInfo> {
        let Some(target) = self
            .target
            .take()
            .filter(|id| ctx.focused_element() == Some(*id) && region.enabled())
        else {
            return surface.after_compute_layout(ctx);
        };
        // Collect geometry only for this invocation. Transforms and scrolling
        // can move the focused control independently of its trigger's center.
        let (info, bounds) = if target == region.id {
            let info = surface.after_compute_layout(ctx)?;
            (info, Some(surface.get_base().world_bounds()))
        } else {
            let mut frame = PresentationFrame::default();
            let info = ctx.capture_presentation(region.id, &mut frame, |ctx| {
                surface.after_compute_layout(ctx)
            })?;
            let bounds = frame
                .geometry(target)
                .map(|geometry| geometry.transform.transform_rect_bbox(geometry.border_box));
            (info, bounds)
        };
        if let Some(visible) = bounds.and_then(|bounds| ctx.clipped_window_bounds(bounds))
            && region.open_at(keyboard_point(visible), 0., ActivationSource::Keyboard)?
        {
            // A separately mounted menu may already have run its layout for this frame.
            ctx.request_redraw();
        }
        Ok(info)
    }
}

// Chromium rounds both edges before taking the integer midpoint of the visible box.
fn keyboard_point(bounds: Rect) -> (f32, f32) {
    let center = bounds.round().center();
    (center.x.floor() as f32, center.y.floor() as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        context_menu::{ContextMenu, ContextMenuContent, ContextMenuState, ContextMenuTrigger},
        theme::Theme,
    };
    use gfx_ui::{elements::Text, testing::with_build_context};

    #[test]
    fn disabled_rebound_and_retired_menus_release_their_keyboard_route() {
        with_build_context(|ctx| {
            let mut trigger = ContextMenuTrigger::<Text>::build(ctx).unwrap();
            let mut first = ContextMenu::build(ctx).unwrap();
            let mut next = ContextMenu::build(ctx).unwrap();
            let a = ContextMenuState::default();
            let b = ContextMenuState::default();
            for (menu, state) in [(&mut first, &a), (&mut next, &b)] {
                menu.configure(
                    ctx,
                    &Theme::default(),
                    state,
                    Default::default(),
                    Default::default(),
                    |_: &mut Box<ContextMenuContent<Text>>, _, _| Ok(()),
                )
                .unwrap();
            }
            trigger
                .configure(ctx, &first.context(), Default::default())
                .unwrap();
            let child = trigger.body_mut().id();
            let keyboard = &trigger.region.keyboard;
            assert!(keyboard.enabled.get_val());
            keyboard.target.set(Some(child));
            a.disabled.set(true);
            assert!(!keyboard.enabled.get_val());
            assert_eq!(keyboard.target.get(), None);
            a.disabled.set(false);
            keyboard.target.set(Some(child));
            trigger
                .configure(ctx, &next.context(), Default::default())
                .unwrap();
            let keyboard = &trigger.region.keyboard;
            assert_eq!(keyboard.target.get(), None);
            a.disabled.set(true);
            assert!(keyboard.enabled.get_val());
            drop(next);
            b.disabled.set(true);
            b.disabled.set(false);
            assert!(
                !keyboard.enabled.get_val(),
                "retired shortcut still shadows outer menus"
            );
            a.disabled.set(false);
            trigger
                .configure(ctx, &first.context(), Default::default())
                .unwrap();
            let keyboard = &trigger.region.keyboard;
            assert!(keyboard.enabled.get_val());
            ctx.remove(first.id()).unwrap();
            assert!(!keyboard.enabled.get_val(), "retained widget after unmount");
            assert!(!a.disabled.get_val(), "owner cleanup changed caller state");
        });
    }

    #[test]
    fn keyboard_anchor_uses_rounded_edges_before_centering() {
        assert_eq!(keyboard_point(Rect::new(98., 82., 173., 102.)), (135., 92.));
        assert_eq!(
            keyboard_point(Rect::new(98.49, 82.49, 173.49, 102.49)),
            (135., 92.)
        );
        assert_eq!(
            keyboard_point(Rect::new(98.5, 82.5, 173.5, 102.5)),
            (136., 93.)
        );
        assert_eq!(
            keyboard_point(Rect::new(98.9, 82.9, 174.49, 103.49)),
            (136., 93.)
        );
    }
}
