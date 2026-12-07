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
    // A pre sets its CSS direction independently of the surrounding text direction.
    let behavior_direction = if value.data.thin.get() {
        s.direction
    } else {
        c.0.viewport_direction.get_val()
    };
    let rtl = horizontal && behavior_direction == Direction::Rtl;
    let css_rtl = s.direction == Direction::Rtl;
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
        if css_rtl {
            thumb.margin.right * 2.
        } else {
            thumb.margin.left * 2.
        }
    } else {
        thumb.margin.top + thumb.margin.bottom
    };
    let (viewport, content, offset) = if horizontal {
        (s.viewport.0, s.content.0, s.scroll_left())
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
        if value.data.thin.get()
            && let Some(hold) = value.data.thin_hold.get()
        {
            let (cross, origin) = if horizontal {
                (root.size.height, thumb.location.x)
            } else {
                (root.size.width, thumb.location.y)
            };
            hold.measure(
                &value.data,
                super::thin::Rail {
                    span,
                    cross,
                    origin,
                    extent,
                    travel: geometry.visual_offset(geometry.maximum, false),
                    maximum: geometry.maximum,
                    viewport,
                    rtl,
                },
            )?;
        }
    }
    let mounted = value.data.mounted.get_val();
    if let Some(reference) = value.data.reference.borrow().as_ref() {
        reference.update(axis, mounted, (root.size.width, root.size.height))?;
    }
    Ok(changed)
}
