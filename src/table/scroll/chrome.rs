//! Classic scrollbar presentation for the Windows Table scrollport.
use super::{Scroll, TableGridSurface, axis::Axis};
use crate::bindings::Bindings;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{Empty, ScrollAxis, ScrollBar, ScrollBarPressMotion},
    input::MouseButton,
    layout::StyleExt,
    lib::taffy::Display,
    motion::Ease,
    prelude::{flex_column, flex_row, pct, px},
    props::BorderRadius,
    var::StateCell,
};
use std::{rc::Rc, time::Duration};

pub(super) const GUTTER: f32 = 15.0;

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
        strip.surface_mut().color(Color::rgb(252, 252, 252));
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
    bar.pass_scroll_input_to_ancestor()
        .interaction_thickness(GUTTER)
        .paint_thickness(9.0)
        .center_paint(true)
        .show_endpoints(true)
        .endpoint_extent(18.0)
        .arrow_extent(8.0)
        .arrow_corner_radius(1.0)
        .min_thumb(17.0)
        .round_thumb_length(true);
    bar.set_press_motion(
        ctx,
        ScrollBarPressMotion {
            step_duration: Duration::from_millis(150),
            step_easing: Ease::CubicBezier(0.42, 0.0, 0.58, 1.0),
            hold_delay: Duration::from_millis(250),
            steps_per_second: 20.0,
        },
    )?;
    let axis = Rc::downgrade(axis);
    bar.root_mut()
        .on_mouse_down(ctx, MouseButton::Left, move |_| {
            if let Some(axis) = axis.upgrade() {
                axis.stop_keyboard();
            }
            Ok(())
        });
    let thumb = part_color(ctx, &mut bar.thumb_target);
    let (left, right) = bar.endpoint_targets_mut();
    let decrement = part_color(ctx, left);
    let increment = part_color(ctx, right);
    bar.thumb
        .border_radius(BorderRadius::all(4.5))
        .color(&thumb);
    bar.decrement_arrow.color(&decrement);
    bar.increment_arrow.color(&increment);
    Ok(())
}

fn part_color(ctx: &mut BuildContext, target: &mut Empty) -> StateCell<Color> {
    const IDLE: Color = Color::rgb(139, 139, 139);
    const HOVER: Color = Color::rgb(99, 99, 99);
    let tint = StateCell::new(IDLE);
    let inside = tint.clone();
    target.on_hovered(ctx, move |_| {
        inside.set_if_changed(HOVER);
        Ok(())
    });
    let outside = tint.clone();
    target.on_hovered_out(ctx, move |_| {
        outside.set_if_changed(IDLE);
        Ok(())
    });
    tint
}
