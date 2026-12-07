//! Classic horizontal scrollbar presentation for the Windows Table scrollport.
use super::{Scroll, TableGridSurface, TableScrollbarMode};
use crate::bindings::Bindings;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{Empty, ScrollBarPressMotion, ScrollBarX},
    input::MouseButton,
    layout::StyleExt,
    lib::taffy::Display,
    motion::Ease,
    prelude::{flex_column, pct, px},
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
        .viewport
        .display(Display::Flex)
        .flex_direction(flex_column())
        .width(pct(100.0))
        .min_height(px(0.0))
        .flex_grow(1.0)
        .flex_shrink(1.0);
    surface.viewport.clip_children(true);

    let bindings = Bindings::default();
    bindings.attach(ctx, surface.id())?;
    let mode = scroll.mode.clone();
    let overflow = scroll.overflow.clone();
    let visible = bindings.cell([mode.dependency(), overflow.dependency()], move || {
        mode.get_val() == TableScrollbarMode::Classic && overflow.get_val()
    });
    surface
        .gutter
        .width(pct(100.0))
        .height(px(GUTTER))
        .flex_shrink(0.0)
        .visible(&visible);
    // This is platform chrome. The registry changes its tokens in dark mode
    // while leaving the browser's color-scheme at its default.
    surface
        .gutter
        .surface_mut()
        .color(Color::rgb(252, 252, 252));

    configure_bar(ctx, &mut surface.scrollbar, scroll)?;
    Ok(())
}

fn configure_bar(
    ctx: &mut BuildContext,
    bar: &mut ScrollBarX,
    scroll: &Rc<Scroll>,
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
    let scroll = Rc::downgrade(scroll);
    bar.root_mut()
        .on_mouse_down(ctx, MouseButton::Left, move |_| {
            if let Some(scroll) = scroll.upgrade() {
                scroll.stop_keyboard();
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
