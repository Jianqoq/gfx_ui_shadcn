//! Browser CSS scrollbars reserve endpoint space and keep ordinary track input.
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

#[derive(Clone, Copy)]
pub(crate) enum CssScrollbar {
    Thin,
    Classic,
}

impl CssScrollbar {
    pub(crate) const fn thickness(self) -> f32 {
        match self {
            Self::Thin => 10.,
            Self::Classic => 15.,
        }
    }

    pub(super) const fn inset(self) -> f32 {
        match self {
            Self::Thin => 2.,
            Self::Classic => 3.,
        }
    }

    pub(super) const fn track_inset(self) -> f32 {
        match self {
            Self::Thin => 10.,
            Self::Classic => 18.,
        }
    }

    pub(super) fn thumb_color(self, mode: Mode) -> Color {
        match self {
            Self::Classic => Color::rgb(139, 139, 139),
            Self::Thin if mode == Mode::Dark => Color::rgb(107, 107, 107),
            Self::Thin => Color::rgb(140, 140, 140),
        }
    }
}

mod drag;
mod hold;
pub(super) use drag::Drag;
pub(super) use hold::{Hold, Rail};

pub(super) fn render(value: &mut ScrollBar, ctx: &mut RenderCtx) -> Recording {
    value.inner.render(ctx)?;
    let Some((skin, tokens)) = &value.css_skin else {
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
    let color = skin.thumb_color(tokens.get_val().mode);
    let paint = Brush::Solid(PaintColor::from_rgba8(color.r, color.g, color.b, color.a));
    let (axis, cross) = (f64::from(axis), f64::from(cross));
    let extent = f64::from(skin.thickness()).min(axis * 0.5);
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
