//! Browser-default keyboard and wheel scrolling plus explicit source user intent.
//! Core owns wheel sensitivity/clamping; observing intent never applies that delta twice.
use super::{Link, MessageScrollerProvider, ScrollMotion};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, ScrollBarX, ScrollBarY},
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{PointerButtonChange, PointerButtonObserver},
    scene::scroll::ScrollParent,
};
fn intent(link: &Link, motion: &ScrollMotion) {
    motion.cancel_movement();
    let provider = link.borrow().as_ref().and_then(std::rc::Weak::upgrade);
    if let Some(provider) = provider {
        MessageScrollerProvider(provider).user_scroll_intent();
    }
}
fn observe_intent(
    ctx: &mut BuildContext,
    target: &mut impl Widget,
    link: &Link,
    motion: &ScrollMotion,
) {
    let (source, animation) = (link.clone(), motion.clone());
    target.on_wheel(ctx, move |_| {
        intent(&source, &animation);
        Ok(())
    });
    let (source, animation) = (link.clone(), motion.clone());
    target.on_scroll_by(ctx, move |_| {
        intent(&source, &animation);
        Ok(())
    });
}
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut Rect,
    rail: &mut ScrollBarY,
    horizontal_rail: &mut ScrollBarX,
    link: &Link,
    motion: &ScrollMotion,
) -> gfx_ui::errors::Result<PointerButtonObserver> {
    observe_intent(ctx, root, link, motion);
    // Browser-native scrollbar gestures interrupt UA smooth scrolling at pointer-down.
    // Wheel/key observation alone left our Motion track fighting a real thumb drag.
    let (source, animation) = (link.clone(), motion.clone());
    let (rail_id, horizontal_id) = (rail.id(), horizontal_rail.id());
    // Chrome dispatch can belong to a private native thumb/track target. Observe the real
    // pointer ancestry after dispatch instead of relying on a parent MouseDown bubbling.
    let buttons = ctx.pointer_button_observer(root.id(), move |event| {
        if matches!(
            event.change,
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                ..
            }
        ) && (event.pointer.is_within(rail_id) || event.pointer.is_within(horizontal_id))
        {
            intent(&source, &animation);
        }
        Ok(())
    })?;
    let horizontal = horizontal_rail.controller();
    let shifted = horizontal.clone();
    root.on_wheel(ctx, move |event| {
        let (x, y) = event.remaining_delta();
        if x == 0.
            && y != 0.
            && event.event.modifiers.shift_key()
            && !event.event.modifiers.control_key()
        {
            // Chromium treats Shift+wheel as horizontal input even without horizontal overflow.
            shifted.scroll_wheel(y)?;
            event.consume_delta(0., y);
        }
        Ok(())
    });
    rail.delegate_scroll_input_to(root, ctx);
    horizontal_rail.delegate_scroll_input_to(root, ctx);
    ctx.set_scroll_parent(root.id(), ScrollParent::None)?;
    let (source, animation, control, id) =
        (link.clone(), motion.clone(), rail.controller(), root.id());
    root.on_keyboard_input(ctx, move |e, mods| {
        if e.event.state != ElementState::Pressed {
            return Ok(());
        }
        let Key::Named(key) = e.event.logical_key else {
            return Ok(());
        };
        if matches!(key, NamedKey::ArrowLeft | NamedKey::ArrowRight) {
            // The browser scrolls inline on these keys. Source deliberately omits them
            // from the keys that interrupt vertical auto-follow.
            if e.is_focused(id) && !mods.alt_key() && !mods.super_key() && !mods.control_key() {
                let delta = if key == NamedKey::ArrowRight {
                    40.
                } else {
                    -40.
                };
                horizontal.scroll_by(delta)?;
                e.request_redraw();
            }
            return Ok(());
        }
        if !matches!(
            key,
            NamedKey::ArrowUp
                | NamedKey::ArrowDown
                | NamedKey::Home
                | NamedKey::End
                | NamedKey::PageUp
                | NamedKey::PageDown
                | NamedKey::Space
        ) {
            return Ok(());
        }
        // Source observes intent for a descendant's bubbling key too, but native default
        // scrolling must not steal editing keys from an independently focused input.
        intent(&source, &animation);
        if !e.is_focused(id) || mods.alt_key() || mods.super_key() {
            return Ok(());
        }
        let page = control.viewport_extent() * 0.875;
        let next = match key {
            NamedKey::Home => 0.,
            NamedKey::End => control.max_offset(),
            NamedKey::ArrowUp => control.logical_offset() - 40.,
            NamedKey::ArrowDown => control.logical_offset() + 40.,
            NamedKey::PageUp => control.logical_offset() - page,
            NamedKey::PageDown => control.logical_offset() + page,
            NamedKey::Space => {
                control.logical_offset() + if mods.shift_key() { -page } else { page }
            }
            _ => unreachable!(),
        };
        control.set_offset(next)?;
        e.request_redraw();
        Ok(())
    });
    Ok(buttons)
}
