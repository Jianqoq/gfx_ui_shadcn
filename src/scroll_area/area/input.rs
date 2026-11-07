//! Source viewport input and root pointer ancestry, independent of layout and attribute publication.
use super::super::ScrollAreaContext;
use crate::direction::Direction;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    input::{ElementState, Key, NamedKey},
    interaction::PointerObserver,
    var::StateCell,
};
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut Rect,
    viewport: &mut Rect,
    context: &ScrollAreaContext,
    user_scroll: &StateCell<bool>,
) -> gfx_ui::errors::Result<PointerObserver> {
    let activity = context.0.activity.clone();
    let (root_id, viewport_id) = (root.id(), viewport.id());
    // Hover hooks notify the frontmost native owner. Observe the real hit ancestry to model
    // the source root's descendant pointer-enter/move behavior without another hit surface.
    let pointer = ctx.pointer_observer(root_id, move |event| {
        activity.hover(event.is_within(root_id))?;
        if event.is_within(viewport_id) {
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
    viewport.on_wheel(ctx, move |e| {
        if !enabled.get_val() {
            return Ok(());
        }
        c.0.activity.input()?;
        if e.event.modifiers.control_key() {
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
    viewport.on_keyboard_input(ctx, move |e, mods| {
        if !enabled.get_val() {
            return Ok(());
        }
        if e.event.state == ElementState::Pressed {
            c.0.activity.input()?;
        }
        if e.event.state != ElementState::Pressed
            || !e.is_focused(viewport_id)
            || mods.control_key()
            || mods.alt_key()
            || mods.super_key()
        {
            return Ok(());
        }
        let s = c.snapshot()?;
        let sign = if s.direction == Direction::Rtl {
            -1.
        } else {
            1.
        };
        let mut next = s.offset;
        match e.event.logical_key {
            Key::Named(NamedKey::ArrowDown) => next.1 += 40.,
            Key::Named(NamedKey::ArrowUp) => next.1 -= 40.,
            Key::Named(NamedKey::ArrowRight) => next.0 += 40. * sign,
            Key::Named(NamedKey::ArrowLeft) => next.0 -= 40. * sign,
            Key::Named(NamedKey::PageDown) => next.1 += s.viewport.1 * 0.875,
            Key::Named(NamedKey::PageUp) => next.1 -= s.viewport.1 * 0.875,
            Key::Named(NamedKey::Home) => next.1 = 0.,
            Key::Named(NamedKey::End) => next.1 = s.maximum().1,
            Key::Named(NamedKey::Space) => {
                next.1 += s.viewport.1 * 0.875 * if mods.shift_key() { -1. } else { 1. }
            }
            _ => return Ok(()),
        }
        c.scroll_to(next.0, next.1)?;
        Ok(())
    });
    Ok(pointer)
}
