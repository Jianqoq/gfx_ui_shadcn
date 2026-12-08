//! The classic browser scrollbar used by controls with the default Windows color scheme.
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{Empty, ScrollAxis, ScrollBar, ScrollBarPressMotion},
    motion::Ease,
    props::BorderRadius,
    var::StateCell,
};
use std::time::Duration;

pub(crate) const GUTTER: f32 = 15.;
pub(crate) const TRACK: Color = Color::rgb(252, 252, 252);

pub(crate) fn configure<D: ScrollAxis>(
    ctx: &mut BuildContext,
    bar: &mut ScrollBar<D>,
) -> anyhow::Result<()> {
    bar.pass_scroll_input_to_ancestor()
        .interaction_thickness(GUTTER)
        .paint_thickness(9.)
        .center_paint(true)
        .show_endpoints(true)
        .endpoint_extent(18.)
        .arrow_extent(8.)
        .arrow_corner_radius(1.)
        .min_thumb(17.)
        .round_thumb_length(true);
    bar.set_press_motion(
        ctx,
        ScrollBarPressMotion {
            step_duration: Duration::from_millis(150),
            step_easing: Ease::CubicBezier(0.42, 0., 0.58, 1.),
            hold_delay: Duration::from_millis(250),
            steps_per_second: 20.,
        },
    )?;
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
