//! Edge-aligned value projection uses committed control and thumb geometry.
use super::*;
pub(super) fn after(v: &mut Slider, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let Some(s) = v.configured.as_ref() else {
        return Ok(false);
    };
    let base = v.inner.control.get_base();
    let size = base.get_size();
    let inverse = base
        .inverse_world_transform()
        .ok_or_else(|| anyhow::anyhow!("Slider control transform is not invertible"))?;
    let layout = ctx.tree.layout(v.inner.control.id())?;
    let vertical = s.orientation == SliderOrientation::Vertical;
    v.pointer.geometry.set(pointer::Geometry {
        size,
        inverse,
        start: if vertical {
            layout.border.top + layout.padding.top
        } else {
            layout.border.left + layout.padding.left
        },
        end: if vertical {
            layout.border.bottom + layout.padding.bottom
        } else {
            layout.border.right + layout.padding.right
        },
    });
    let mut changed = false;
    let parts = v.parts.borrow();
    let axis = if vertical { size.1 } else { size.0 };
    for part in parts.iter() {
        let Some(value) =
            s.values
                .get(if matches!(s.value, super::super::SliderValue::Scalar(_)) {
                    0
                } else {
                    part.ordinal
                })
        else {
            continue;
        };
        let extent = part.size.get();
        let thumb_axis = if vertical { extent.1 } else { extent.0 };
        // The source clamps scalar view values, not array geometry. Keeping raw array
        // percentages preserves authored out-of-domain thumbs instead of snapping to endpoints.
        let percent = ((*value - s.scale.min) / (s.scale.max - s.scale.min)) as f32;
        let distance = thumb_axis * 0.5 + (axis - thumb_axis) * percent;
        // CSS inline-start anchors and DirectionProvider's translation sign are independent.
        let point = if vertical {
            (
                (size.0 - extent.0) * 0.5,
                size.1 - distance - extent.1 * 0.5,
            )
        } else {
            let anchor = if s.css_direction == Direction::Rtl {
                size.0 - distance - extent.0
            } else {
                distance
            };
            let shift = if v.direction.source().get_val() == Direction::Rtl {
                extent.0 * 0.5
            } else {
                -extent.0 * 0.5
            };
            (anchor + shift, (size.1 - extent.1) * 0.5)
        };
        if part.position.get_val() != point {
            part.position.set(point);
            changed = true;
        }
    }
    let extent = parts.first().map_or(0., |p| {
        if vertical {
            p.size.get().1
        } else {
            p.size.get().0
        }
    });
    let position = |value: f64| {
        extent * 0.5
            + (axis - extent) * ((value - s.scale.min) / (s.scale.max - s.scale.min)) as f32
    };
    let first = if s.values.len() > 1 {
        s.values.first().map_or(0., |v| position(*v))
    } else {
        0.
    };
    let last = s.values.last().map_or(0., |v| position(*v));
    let start = if vertical || s.css_direction == Direction::Rtl {
        axis - last
    } else {
        first
    };
    let length = (last - first).max(0.);
    changed |= v.indicator_start.get_val() != start || v.indicator_length.get_val() != length;
    v.indicator_start.set_if_changed(start);
    v.indicator_length.set_if_changed(length);
    if let Some(id) = v.pointer.pending_focus.take() {
        ctx.request_focus(id, false);
    }
    Ok(changed)
}
