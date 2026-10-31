//! Foreground textarea resize affordance; preserves focus and owns its drag transaction.
use super::{Mode, TextFieldState};
use crate::{
    bindings::Bindings,
    theme::{Theme, alpha},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    input::{CursorIcon, MouseButton},
    layout::StyleExt,
    prelude::*,
    var::StateCell,
};
use std::rc::Rc;
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut Rect,
    resize: &mut Svg,
    scope: &Bindings,
    theme: &Theme,
    state: &TextFieldState,
    mode: Mode,
) -> gfx_ui::errors::Result<()> {
    let user_height = StateCell::new(None::<f32>);
    if mode == Mode::Multiline {
        let h = user_height.clone();
        root.height(&scope.cell([h.dependency()], move || {
            h.get_val().map_or(
                gfx_ui::lib::taffy::Dimension::auto(),
                gfx_ui::lib::taffy::Dimension::length,
            )
        }));
    }
    resize
        .visible(mode == Mode::Multiline)
        .width(px(8.0))
        .height(px(8.0))
        .position(absolute())
        .inset_right(px(2.0))
        .inset_bottom(px(2.0))
        .cursor_icon(CursorIcon::NsResize);
    resize.semantics_handle().set_excluded(true);
    // Resizing keeps the editor's focus and its IME/selection ownership.
    resize.preserve_focus_on_pointer();
    let tokens = theme.tokens.clone();
    let disabled = state.disabled.clone();
    let color = scope.cell([tokens.dependency(), disabled.dependency()], move || {
        alpha(
            tokens.get_val().muted_foreground,
            if disabled.get_val() { 0.25 } else { 0.5 },
        )
    });
    resize.current_color(&color).data(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8" fill="none" stroke="currentColor" stroke-width=".7"><path d="M7 1 1 7M7 4 4 7"/></svg>"#)?;
    let enabled = resize.interaction_handle();
    scope.watch(&state.disabled, move |disabled| {
        enabled.set_enabled(!disabled)
    });
    if mode == Mode::Multiline {
        let drag = Rc::new(std::cell::Cell::new((0.0_f32, 64.0_f32, None::<f32>)));
        resize.on_mouse_down(ctx, MouseButton::Left, |_| Ok(()));
        let start = drag.clone();
        let current = user_height.clone();
        let root = root.id();
        resize.on_drag_started(ctx, move |e| {
            let h = e.size(root)?.1;
            start.set((e.event.start_y, h, current.get_val()));
            current.set(Some((h + e.event.y - e.event.start_y).max(64.0)));
            Ok(())
        });
        let start = drag.clone();
        let current = user_height.clone();
        resize.on_drag(ctx, move |e| {
            let (y, h, _) = start.get();
            current.set(Some((h + e.event.y - y).max(64.0)));
            Ok(())
        });
        resize.on_drag_ended(ctx, move |e| {
            if e.event.cancelled {
                user_height.set(drag.get().2);
            }
            Ok(())
        });
    }
    Ok(())
}
