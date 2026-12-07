//! Native thin preformatted rails reserve endpoint space and keep ordinary track input.
use super::{ScrollBar, ScrollOrientation};
use crate::theme::Mode;
use gfx_ui::{
    Color,
    build::{Recording, RenderCtx, Widget},
    layout::StyleExt,
    rendering::backend::{
        Brush, FillRule, PaintColor,
        kurbo::{Affine, BezPath},
    },
};

pub(super) const THICKNESS: f32 = 10.;
mod drag;
mod hold;
pub(super) use drag::Drag;
pub(super) use hold::{Hold, Rail};

pub(super) fn thumb_color(mode: Mode) -> Color {
    if mode == Mode::Dark {
        Color::rgb(107, 107, 107)
    } else {
        Color::rgb(140, 140, 140)
    }
}

pub(super) fn render(value: &mut ScrollBar, ctx: &mut RenderCtx) -> Recording {
    value.inner.render(ctx)?;
    let Some(tokens) = &value.thin_skin else {
        return Recording::Continue(());
    };
    let root = value.inner.root.get_base();
    if !value.inner.root.is_visible() {
        return Recording::Continue(());
    }
    let (width, height) = root.get_size();
    let horizontal = value.data.orientation.get_val() == ScrollOrientation::Horizontal;
    let (axis, cross) = if horizontal {
        (width, height)
    } else {
        (height, width)
    };
    if axis <= 0. || cross <= 0. {
        return Recording::Continue(());
    }
    let color = thumb_color(tokens.get_val().mode);
    let paint = Brush::Solid(PaintColor::from_rgba8(color.r, color.g, color.b, color.a));
    let (axis, cross) = (f64::from(axis), f64::from(cross));
    let extent = f64::from(THICKNESS).min(axis * 0.5);
    let half = (extent * 0.5).min(cross * 0.5);
    let mut arrows = BezPath::new();
    for (center, sign) in [(extent * 0.5, -1.), (axis - extent * 0.5, 1.)] {
        arrows.move_to((center + sign * half * 0.5, cross * 0.5));
        arrows.line_to((center - sign * half * 0.5, cross * 0.5 - half * 0.6));
        arrows.line_to((center - sign * half * 0.5, cross * 0.5 + half * 0.6));
        arrows.close_path();
    }
    let transform = root.world_transform()
        * if horizontal {
            Affine::IDENTITY
        } else {
            Affine::new([0., 1., 1., 0., 0., 0.])
        };
    ctx.target_canvas
        .push_path(arrows, paint, transform, FillRule::NonZero, 0.1);
    Recording::Continue(())
}
