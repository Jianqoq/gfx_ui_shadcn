//! Measure real tracks and publish the viewport's shared thumb size for each axis.
use super::ScrollBar;
use crate::{
    direction::Direction,
    scroll_area::{
        ScrollOrientation,
        geometry::BarGeometry,
        rails::{Track, WheelRoute},
    },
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
    // CSS direction and the viewport's behavioral Direction context are independent.
    let behavior_direction = if thin {
        snapshot.direction
    } else {
        c.0.viewport_direction.get_val()
    };
    let rtl = horizontal && behavior_direction == Direction::Rtl;
    let root_node = ctx.tree.node(value.inner.root.id())?;
    let thumb_node = ctx.tree.node(value.inner.thumb.id())?;
    // The authored track direction sets logical insets and the default thumb direction.
    // Taffy owns flex alignment, and an authored thumb direction takes precedence.
    let direction = root_node.style().direction;
    let mut changed = value.data.inline_direction.get_val() != direction;
    value.data.inline_direction.set_if_changed(direction);
    let root = root_node.layout();
    let thumb = thumb_node.layout();
    // Standard Scroll Area reads CSSOM offsetWidth/Height before calculating the
    // thumb or reserving the corner. Taffy still paints the authored fractional box.
    let (s, width, height) = if thin {
        (snapshot, root.size.width, root.size.height)
    } else {
        (
            snapshot.source_metrics(),
            root.size.width.round(),
            root.size.height.round(),
        )
    };
    let span = if horizontal { width } else { height };
    let padding = if horizontal {
        root.padding.left + root.padding.right
    } else {
        root.padding.top + root.padding.bottom
    };
    // The source doubles margin-inline-start in horizontal orientation for Safari.
    let margin = if horizontal {
        if thumb_node.style().direction.is_rtl() {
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
    let mounted = value.data.mounted.get_val();
    let refs = value.data.reference.borrow();
    let Some(reference) = refs.as_ref() else {
        return Ok(false);
    };
    let rails = &c.0.rails;
    reference.update(axis, mounted, (width, height))?;
    reference.stage_wheel((mounted && !thin).then(|| WheelRoute {
        axis,
        direction: value.data.direction.get_val(),
    }));
    let current = reference.is_current(rails, axis);
    changed |= if current {
        rails.set_thumb_length(axis, geometry.length)
    } else if !rails.has_current(axis) {
        // The source computes the variable from the viewport when the object ref is empty.
        let fallback = BarGeometry::calculate(viewport, content, viewport, 0., 0.)?;
        rails.set_thumb_length(axis, fallback.length)
    } else {
        false
    };
    if current || thin {
        let delta = geometry.visual_offset(offset, rtl);
        let translation = if horizontal {
            (f64::from(delta), 0.)
        } else {
            (0., f64::from(delta))
        };
        let motion = Affine::translate(translation);
        changed |= value.data.motion.get_val() != motion;
        value.data.motion.set_if_changed(motion);
    } else if !mounted {
        // Source render-null destroys the old thumb and its inline transform.
        changed |= value.data.motion.get_val() != Affine::IDENTITY;
        value.data.motion.set_if_changed(Affine::IDENTITY);
    }
    if value.inner.root.is_visible() {
        let base = value.inner.root.get_base();
        let inverse = base.validated_world_transform(value.inner.id())?.inverse();
        value.data.inverse.set(inverse);
        let thumb_base = value.inner.thumb.get_base();
        value.data.thumb_bounds.set(thumb_base.world_bounds());
        if current {
            let track_bounds = base.world_bounds();
            let mut input = geometry;
            // CSS offsetWidth/Height reads the caller's actual thumb, including overrides.
            input.length = if horizontal {
                thumb.size.width
            } else {
                thumb.size.height
            };
            reference.publish_track(Some(Track {
                origin: if horizontal {
                    track_bounds.x0
                } else {
                    track_bounds.y0
                } as f32,
                input,
            }));
        }
        if thin && let Some(hold) = value.data.thin_hold.get() {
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
