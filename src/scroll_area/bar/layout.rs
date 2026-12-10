//! Update input geometry from the actual rail and paint native thin scrollbars.
use super::ScrollBar;
use crate::scroll_area::{
    ScrollOrientation,
    geometry::BarGeometry,
    rails::{Layout, Track, WheelRoute},
};
use gfx_ui::{
    build::Widget, layout::StyleExt, lib::peniko::kurbo::Affine, scene::scene_ctx::SceneCtx,
};

pub(super) fn measure(value: &mut ScrollBar, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    value.refresh_attributes()?;
    let Some(c) = value.data.context.borrow().clone() else {
        return Ok(false);
    };
    let snapshot = c.snapshot()?;
    let axis = value.data.orientation.get_val();
    let horizontal = axis == ScrollOrientation::Horizontal;
    let thin = value.data.thin.get();
    let root_node = ctx.tree.node(value.inner.root.id())?;
    let thumb_node = ctx.tree.node(value.inner.thumb.id())?;
    // The authored track direction sets logical insets and the default thumb direction.
    // Taffy owns flex alignment, and an authored thumb direction takes precedence.
    let direction = root_node.style().direction;
    let mut changed = value.data.inline_direction.get_val() != direction;
    value.data.inline_direction.set_if_changed(direction);

    let layout = Layout::read(
        ctx.tree,
        value.inner.root.id(),
        value.inner.thumb.id(),
        axis,
        thin,
    )?;
    let span = layout.span(axis);
    let s = if thin {
        snapshot
    } else {
        snapshot.source_metrics()
    };
    let (viewport, content, offset) = if horizontal {
        (s.viewport.0, s.content.0, s.scroll_left())
    } else {
        (s.viewport.1, s.content.1, s.offset.1)
    };
    let refs = value.data.reference.borrow();
    let Some(reference) = refs.as_ref() else {
        return Ok(false);
    };
    let rails = &c.0.rails;
    let mounted = value.data.mounted.get_val();
    reference.stage_wheel((mounted && !thin).then(|| WheelRoute {
        axis,
        direction: value.data.direction.get_val(),
    }));
    let current = reference.is_current(rails, axis);
    let rtl = horizontal && snapshot.direction == crate::direction::Direction::Rtl;
    let thin_geometry = if thin && mounted {
        let geometry =
            BarGeometry::calculate(viewport, content, span, layout.padding, layout.margin)?;
        if current {
            changed |= rails.set_thumb_length(axis, geometry.length);
        }
        let delta = f64::from(geometry.visual_offset(offset, rtl));
        let translation = if horizontal { (delta, 0.) } else { (0., delta) };
        let motion = Affine::translate(translation);
        changed |= value.data.motion.get_val() != motion;
        value.data.motion.set_if_changed(motion);
        Some(geometry)
    } else {
        None
    };
    if value.inner.root.is_visible() {
        let base = value.inner.root.get_base();
        let inverse = base.validated_world_transform(value.inner.id())?.inverse();
        value.data.inverse.set(inverse);
        if current {
            let track_bounds = base.world_bounds();
            let thumb = thumb_node.layout();
            // Input reads the current CSSOM dimensions, including authored thumb overrides.
            let input = BarGeometry {
                span,
                length: if horizontal {
                    thumb.size.width
                } else {
                    thumb.size.height
                },
                padding: layout.padding,
                margin: layout.margin,
                maximum: (content - viewport).max(0.),
            };
            reference.publish_track(Some(Track {
                origin: if horizontal {
                    track_bounds.x0
                } else {
                    track_bounds.y0
                } as f32,
                input,
                thumb: value.inner.thumb.id(),
            }));
        }
        if let Some(geometry) = thin_geometry
            && let Some(hold) = value.data.thin_hold.get()
        {
            let root = root_node.layout();
            let thumb = thumb_node.layout();
            let thumb_base = value.inner.thumb.get_base();
            let extent = if horizontal {
                thumb_base.get_size().0
            } else {
                thumb_base.get_size().1
            };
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
    } else if current {
        reference.publish_track(None);
    }
    Ok(changed)
}
