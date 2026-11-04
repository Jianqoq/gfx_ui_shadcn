//! Insets retain each thumb's measured percentage, independently of subsequent box changes.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Measurement {
    input: f64,
    position: Option<f64>,
}
fn changed_number(a: f64, b: f64) -> bool {
    // React effect dependencies use Object.is: NaNs compare equal and signed zeros differ.
    a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan())
}
fn update_thumb(
    part: &thumb::Part,
    s: &SliderSnapshot,
    size: (f32, f32),
    behavior_direction: Direction,
    indicator: &mut (Option<f64>, Option<f64>),
) -> bool {
    if !part.ready.get() {
        return false;
    }
    let index = if s.values.len() > 1 { part.ordinal } else { 0 };
    let Some(value) = s.values.get(index) else {
        return false;
    };
    let vertical = s.orientation == SliderOrientation::Vertical;
    let extent = part.size.get();
    let axis = f64::from(if vertical { size.1 } else { size.0 });
    let thumb_axis = f64::from(if vertical { extent.1 } else { extent.0 });
    let input = (*value - s.scale.min) * 100. / (s.scale.max - s.scale.min);
    let mut measurement = part.measurement.get();
    // In the pinned source, the initial thumb effect runs before its parent's ref exists,
    // so no ResizeObserver is registered. Its microtask measures after mount; thereafter
    // only this thumb's value percentage refreshes its cache. Resizing, changing orientation
    // or removing a neighbour must not recompute other thumbs or indicator endpoints.
    if measurement.is_none_or(|old| changed_number(old.input, input)) {
        let position = (thumb_axis * 0.5 + (axis - thumb_axis) * input / 100.) / axis * 100.;
        let next = position.is_finite().then_some(position);
        measurement = Some(Measurement {
            input,
            position: next,
        });
        part.measurement.set(measurement);
        if index == 0 {
            indicator.0 = next;
        } else if index == s.values.len() - 1 {
            indicator.1 = next;
        }
    }
    let position = measurement.and_then(|m| m.position);
    let distance = (axis * position.unwrap_or(0.) / 100.) as f32;
    let point = if vertical {
        (
            (size.0 - extent.0) * 0.5,
            size.1 - distance - extent.1 * 0.5,
        )
    } else {
        // CSS inline-start and DirectionProvider's translate sign remain independent.
        let anchor = if s.css_direction == Direction::Rtl {
            size.0 - distance - extent.0
        } else {
            distance
        };
        let shift = if behavior_direction == Direction::Rtl {
            extent.0 * 0.5
        } else {
            -extent.0 * 0.5
        };
        (anchor + shift, (size.1 - extent.1) * 0.5)
    };
    let mut changed = part.visible.get_val() != position.is_some();
    part.visible.set_if_changed(position.is_some());
    if part.position.get_val() != point {
        part.position.set(point);
        changed = true;
    }
    changed
}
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
    for part in v.parts.borrow().iter() {
        changed |= update_thumb(
            part,
            s,
            size,
            v.direction.source().get_val(),
            &mut v.indicator_position,
        );
    }
    let track_size = v.inner.track.get_base().get_size();
    let axis = f64::from(if vertical { track_size.1 } else { track_size.0 });
    let range = s.values.len() > 1;
    let (first, last) = v.indicator_position;
    let start = if range { first.unwrap_or(0.) } else { 0. };
    let percent = if range {
        last.unwrap_or(0.) - first.unwrap_or(0.)
    } else {
        first.unwrap_or(0.)
    };
    // CSS rejects a negative percentage size. The source's horizontal relative block then
    // stretches to its track; its vertical absolute block, with no children, has zero height.
    let length = (if percent >= 0. && percent.is_finite() {
        axis * percent / 100.
    } else if vertical {
        0.
    } else {
        axis
    }) as f32;
    let start = if vertical || s.css_direction == Direction::Rtl {
        axis as f32 - length - (axis * start / 100.) as f32
    } else {
        (axis * start / 100.) as f32
    };
    let visible = first.is_some() && (!range || last.is_some());
    changed |= v.indicator_visible.get_val() != visible
        || v.indicator_start.get_val() != start
        || v.indicator_length.get_val() != length;
    v.indicator_visible.set_if_changed(visible);
    v.indicator_start.set_if_changed(start);
    v.indicator_length.set_if_changed(length);
    if let Some(id) = v.pointer.pending_focus.take() {
        ctx.request_focus(id, false);
    }
    Ok(changed)
}
