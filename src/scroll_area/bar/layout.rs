//! Read committed layout metrics; update only the source thumb's intrinsic length and transform.
use super::{BarGeometry, ScrollBar};
use crate::{direction::Direction, scroll_area::ScrollOrientation};
use gfx_ui::{
    build::Widget,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, Point},
    scene::scene_ctx::SceneCtx,
};
pub(super) fn measure(value: &mut ScrollBar, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    value.refresh_attributes()?;
    let Some(c) = value.data.context.borrow().clone() else {
        return Ok(false);
    };
    let s = c.snapshot()?;
    let axis = value.data.orientation.get_val();
    let horizontal = axis == ScrollOrientation::Horizontal;
    let rtl = horizontal && s.direction == Direction::Rtl;
    let root = ctx.tree.layout(value.inner.root.id())?;
    let thumb = ctx.tree.layout(value.inner.thumb.id())?;
    let span = if horizontal {
        root.size.width
    } else {
        root.size.height
    };
    let padding = if horizontal {
        root.padding.left + root.padding.right
    } else {
        root.padding.top + root.padding.bottom
    };
    // The pinned source doubles margin-inline-start in horizontal orientation for Safari.
    let margin = if horizontal {
        if rtl {
            thumb.margin.right * 2.
        } else {
            thumb.margin.left * 2.
        }
    } else {
        thumb.margin.top + thumb.margin.bottom
    };
    let (viewport, content, offset) = if horizontal {
        (s.viewport.0, s.content.0, s.offset.0)
    } else {
        (s.viewport.1, s.content.1, s.offset.1)
    };
    let geometry = BarGeometry::calculate(viewport, content, span, padding, margin)?;
    let delta = geometry.visual_offset(offset, rtl);
    let motion = if horizontal {
        (f64::from(delta), 0.)
    } else {
        (0., f64::from(delta))
    };
    let changed = value.data.length.get_val() != geometry.length
        || value.data.motion.get_val() != Affine::translate(motion);
    value.data.length.set_if_changed(geometry.length);
    value.data.motion.set_if_changed(Affine::translate(motion));
    // The source's transform uses the computed length, while pointer math uses actual offsetWidth/Height.
    // A caller's size/border/padding override must therefore stay authoritative for interaction.
    let mut input = geometry;
    input.length = if horizontal {
        thumb.size.width
    } else {
        thumb.size.height
    };
    value.data.geometry.set(input);
    if value.inner.root.is_visible() {
        let inverse = value
            .inner
            .root
            .get_base()
            .validated_world_transform(value.inner.id())?
            .inverse();
        value.data.inverse.set(inverse);
        let local = inverse * value.inner.thumb.get_base().world_transform() * Point::ORIGIN;
        let extent = if horizontal {
            value.inner.thumb.get_base().get_size().0
        } else {
            value.inner.thumb.get_base().get_size().1
        };
        value.data.thumb_bounds.set((
            if horizontal {
                local.x as f32
            } else {
                local.y as f32
            },
            extent,
        ));
    }
    let size = root.size;
    let (ox, oy) = s.has_overflow();
    let old = c.0.corner.get_val();
    let next = if ox && oy && c.0.horizontal.get_val() {
        if horizontal {
            (old.0, size.height)
        } else {
            (size.width, old.1)
        }
    } else {
        (0., 0.)
    };
    c.0.corner.set_if_changed(next);
    Ok(changed)
}
