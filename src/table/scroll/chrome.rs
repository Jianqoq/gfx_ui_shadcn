//! Classic scrollbar presentation for the Windows Table scrollport.
use super::{Scroll, TableGridSurface, axis::Axis};
use crate::{bindings::Bindings, scrollbar_chrome};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{ScrollAxis, ScrollBar},
    input::MouseButton,
    layout::StyleExt,
    lib::taffy::Display,
    prelude::{flex_column, flex_row, pct, px},
};
use std::rc::Rc;

pub(super) use crate::scrollbar_chrome::GUTTER;

pub(super) fn install(
    ctx: &mut BuildContext,
    surface: &mut TableGridSurface,
    scroll: &Rc<Scroll>,
) -> gfx_ui::errors::Result<()> {
    surface
        .body
        .flex_direction(flex_row())
        .width(pct(100.0))
        .min_height(px(0.0))
        .flex_grow(1.0)
        .flex_shrink(1.0);
    surface
        .viewport
        .display(Display::Flex)
        .flex_direction(flex_column())
        .min_width(px(0.0))
        .min_height(px(0.0))
        .flex_basis(px(0.0))
        .flex_grow(1.0)
        .flex_shrink(1.0);
    surface.viewport.clip_children(true);

    let bindings = Bindings::default();
    bindings.attach(ctx, surface.id())?;
    let gutters = scroll.viewport_layout.gutters.clone();
    let x = gutters.clone();
    let show_x = bindings.cell([x.dependency()], move || x.get_val().x);
    let y = gutters;
    let show_y = bindings.cell([y.dependency()], move || y.get_val().y);
    surface
        .bottom
        .flex_direction(flex_row())
        .width(pct(100.0))
        .height(px(GUTTER))
        .flex_shrink(0.0)
        .visible(&show_x);
    // This is platform chrome. The registry changes its tokens in dark mode
    // while leaving the browser's color-scheme at its default.
    surface
        .gutter
        .min_width(px(0.0))
        .flex_basis(px(0.0))
        .flex_grow(1.0);
    for strip in [&mut surface.vertical_gutter, &mut surface.corner] {
        strip.width(px(GUTTER)).flex_shrink(0.0).visible(&show_y);
    }
    for strip in [
        &mut surface.gutter,
        &mut surface.vertical_gutter,
        &mut surface.corner,
    ] {
        strip.surface_mut().color(scrollbar_chrome::TRACK);
    }

    configure_bar(ctx, &mut surface.scrollbar, &scroll.x)?;
    configure_bar(ctx, &mut surface.vertical_scrollbar, &scroll.y)?;
    Ok(())
}

fn configure_bar<D: ScrollAxis>(
    ctx: &mut BuildContext,
    bar: &mut ScrollBar<D>,
    axis: &Rc<Axis<D>>,
) -> anyhow::Result<()> {
    scrollbar_chrome::configure(ctx, bar)?;
    let axis = Rc::downgrade(axis);
    bar.root_mut()
        .on_mouse_down(ctx, MouseButton::Left, move |_| {
            if let Some(axis) = axis.upgrade() {
                axis.stop_keyboard();
            }
            Ok(())
        });
    Ok(())
}
