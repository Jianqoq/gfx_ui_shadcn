//! Source viewport input and root pointer ancestry, independent of layout and attribute publication.
use super::super::{ScrollAreaContext, nesting::ScrollViewports};
use crate::direction::Direction;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    input::{ElementState, Key, ModifiersState, NamedKey},
    interaction::{PointerDevice, PointerObserver, component_event::ScrollNavigation},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Pointer {
    observer: PointerObserver,
    within_viewport: Rc<Cell<bool>>,
}

impl Pointer {
    pub(super) fn set_enabled(&self, enabled: bool) {
        if !enabled {
            self.within_viewport.set(false);
        }
        self.observer.set_enabled(enabled);
    }
}

pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut Rect,
    viewport: &mut Rect,
    context: &ScrollAreaContext,
    user_scroll: &StateCell<bool>,
) -> gfx_ui::errors::Result<Pointer> {
    let activity = context.0.activity.clone();
    let (root_id, viewport_id) = (root.id(), viewport.id());
    let within_viewport = Rc::new(Cell::new(false));
    let previous_viewport = within_viewport.clone();
    // The source handles real moves and boundary changes from committed layout. Staying
    // inside a viewport during a re-hit must not restart user-scroll modality.
    let observer = ctx.pointer_hit_observer(root_id, move |event| {
        let hovering = event.is_within(root_id);
        let within_viewport = hovering && event.is_within(viewport_id);
        let was_in_viewport = previous_viewport.replace(within_viewport);
        if (!hovering || event.device() != PointerDevice::Touch)
            && activity.state.get_val().hovering != hovering
        {
            activity.hover(hovering)?;
        }
        if within_viewport && (!event.is_hover_refresh() || !was_in_viewport) {
            activity.input()?;
        }
        Ok(())
    })?;
    let c = context.clone();
    let enabled = user_scroll.clone();
    root.on_scroll_by(ctx, move |e| {
        if !enabled.get_val() {
            return Ok(());
        }
        c.0.activity.input()?;
        let (x, y) = e.remaining_delta();
        let s = c.snapshot()?;
        let sign = if s.direction == Direction::Rtl {
            -1.
        } else {
            1.
        };
        let d = c.scroll_by(-x * sign, -y)?;
        e.consume_delta(-d.0 * sign, -d.1);
        Ok(())
    });
    let c = context.clone();
    // The viewport owns wheel scrolling. Sibling rails handle only their own axis;
    // putting this on the root incorrectly turns a horizontal-track Y wheel into content Y motion.
    let enabled = user_scroll.clone();
    let scroll_viewports = ScrollViewports::window(ctx);
    viewport.on_wheel(ctx, move |e| {
        if !enabled.get_val() {
            return Ok(());
        }
        c.0.activity.input()?;
        if e.event.modifiers.control_key()
            || scroll_viewports
                .upgrade()
                .is_some_and(|viewports| viewports.touchscreen_scrolling())
        {
            return Ok(());
        }
        let (x, y) = e.remaining_delta();
        let s = c.snapshot()?;
        let sign = if s.direction == Direction::Rtl {
            -1.
        } else {
            1.
        };
        // gfx_ui wheel events are native wheel units; semantic scrolling remains exact pixels.
        let d = c.scroll_by(
            -x * super::super::WHEEL_PIXELS * sign,
            -y * super::super::WHEEL_PIXELS,
        )?;
        e.consume_delta(
            -d.0 * sign / super::super::WHEEL_PIXELS,
            -d.1 / super::super::WHEEL_PIXELS,
        );
        Ok(())
    });
    let c = context.clone();
    let viewport_id = viewport.id();
    let enabled = user_scroll.clone();
    let shifted = Rc::new(Cell::new(false));
    let shifted_key = shifted.clone();
    viewport.on_passive_keyboard_input(ctx, move |e, mods| {
        if !enabled.get_val() || e.event.state != ElementState::Pressed {
            return Ok(());
        }
        c.0.activity.input()?;
        shifted_key.set(mods.shift_key());
        // The default renderer route covers navigation keys. Space and Ctrl+Home/End are
        // viewport defaults only when the actual focus target allows these raw inputs.
        if !mods.intersects(ModifiersState::ALT | ModifiersState::SUPER | ModifiersState::ALT_GRAPH)
        {
            let navigation = match e.event.logical_key {
                Key::Named(NamedKey::Space) if !mods.control_key() => Some(if mods.shift_key() {
                    ScrollNavigation::PageUp
                } else {
                    ScrollNavigation::PageDown
                }),
                Key::Named(NamedKey::Home) if mods.control_key() && !mods.shift_key() => {
                    Some(ScrollNavigation::Home)
                }
                Key::Named(NamedKey::End) if mods.control_key() && !mods.shift_key() => {
                    Some(ScrollNavigation::End)
                }
                _ => None,
            };
            if let Some(navigation) = navigation {
                c.viewport_motion().press(&c, navigation)?;
            }
        }
        Ok(())
    });
    let c = context.clone();
    let enabled = user_scroll.clone();
    ctx.on_scroll_key(viewport_id, move |e| {
        if !enabled.get_val() {
            return Ok(false);
        }
        if e.event.focused == viewport_id && shifted.get() {
            return Ok(true);
        }
        if c.viewport_motion().press(&c, e.event.navigation)? {
            e.request_redraw();
            return Ok(true);
        }
        Ok(false)
    })?;
    Ok(Pointer {
        observer,
        within_viewport,
    })
}
