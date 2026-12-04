//! Insets follow each thumb's actual mount and resize-observer lifetime.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Measurement {
    input: f64,
    position: Option<f64>,
    resize: Option<((f32, f32), (f32, f32))>,
}
pub(super) fn content_size(layout: &gfx_ui::lib::taffy::Layout) -> (f32, f32) {
    (
        (layout.size.width
            - layout.padding.left
            - layout.padding.right
            - layout.border.left
            - layout.border.right
            - layout.scrollbar_size.width)
            .max(0.),
        (layout.size.height
            - layout.padding.top
            - layout.padding.bottom
            - layout.border.top
            - layout.border.bottom
            - layout.scrollbar_size.height)
            .max(0.),
    )
}
fn update_thumb(
    part: &thumb::Part,
    s: &SliderSnapshot,
    size: (f32, f32),
    control_content: (f32, f32),
    indicator: &mut (Option<f64>, Option<f64>),
) -> bool {
    if !part.ready.get() {
        return false;
    }
    let index = s.thumb_index(part.ordinal);
    let Some(value) = s.values.get(index) else {
        return false;
    };
    let inset = s.thumb_alignment.inset();
    match part.inset.replace(Some(inset)) {
        None if !inset => part.observe_resize.set(false),
        Some(previous) if previous != inset => {
            // Base's inset-dependent effect reattaches after a mode change, when refs exist.
            // A first-born edge thumb retains its original, different observer lifetime.
            part.observe_resize.set(inset);
            part.measurement.set(None);
        }
        _ => {}
    }
    let vertical = s.orientation == SliderOrientation::Vertical;
    let extent = part.size.get();
    let axis = f64::from(if vertical { size.1 } else { size.0 });
    let thumb_axis = f64::from(if vertical { extent.1 } else { extent.0 });
    let input = (*value - s.scale.min) * 100. / (s.scale.max - s.scale.min);
    let position = if inset {
        let mut measurement = part.measurement.get();
        let resize = part
            .observe_resize
            .get()
            .then_some((control_content, part.content_size.get()));
        if measurement.is_none_or(|old| {
            !crate::slider::state::same_number(old.input, input)
                || old.resize != resize
                // First-born edge thumbs can cache no position while hidden without an
                // observer. Recover only that invalid measurement once extents exist;
                // a previously finite cache keeps its original source semantics.
                || old.position.is_none()
                    && axis.is_finite()
                    && axis > 0.
                    && thumb_axis.is_finite()
                    && thumb_axis > 0.
        }) {
            let position = (thumb_axis * 0.5 + (axis - thumb_axis) * input / 100.) / axis * 100.;
            let next = position.is_finite().then_some(position);
            measurement = Some(Measurement {
                input,
                position: next,
                resize,
            });
            part.measurement.set(measurement);
            if index == 0 {
                indicator.0 = next;
            } else if index == s.values.len() - 1 {
                indicator.1 = next;
            }
        }
        measurement.and_then(|m| m.position)
    } else {
        // Center alignment is a live percentage; it never depends on a measured inset
        // or ResizeObserver, including when a zero-width control still has visible thumbs.
        input.is_finite().then_some(input)
    };
    let distance = (axis * position.unwrap_or(0.) / 100.) as f32;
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
        let direction = part
            .direction
            .get()
            .expect("mounted Thumb owns a direction reading")
            .reading
            .source()
            .get_val();
        let shift = if direction == Direction::Rtl {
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
    v.control_committed = true;
    let control_content = content_size(layout);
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
        changed |= update_thumb(part, s, size, control_content, &mut v.indicator_position);
    }
    let track_size = v.inner.track.get_base().get_size();
    let axis = f64::from(if vertical { track_size.1 } else { track_size.0 });
    let range = s.values.len() > 1;
    let inset = s.thumb_alignment.inset();
    let (first, last) = if inset {
        v.indicator_position
    } else {
        let percent = |value: &f64| (value - s.scale.min) * 100. / (s.scale.max - s.scale.min);
        (s.values.first().map(percent), s.values.last().map(percent))
    };
    let start = if range { first.unwrap_or(0.) } else { 0. };
    let percent = if range {
        last.unwrap_or(0.) - first.unwrap_or(0.)
    } else {
        first.unwrap_or(if inset { 0. } else { f64::NAN })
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
    let visible = !inset || first.is_some() && (!range || last.is_some());
    changed |= v.indicator_visible.get_val() != visible
        || v.indicator_start.get_val() != start
        || v.indicator_length.get_val() != length;
    v.indicator_visible.set_if_changed(visible);
    v.indicator_start.set_if_changed(start);
    v.indicator_length.set_if_changed(length);
    if v.pointer.pending_clear_focus.replace(false)
        && ctx
            .build_context()
            .focused_element()
            .is_some_and(|focused| {
                v.parts
                    .borrow()
                    .iter()
                    .any(|part| part.id.get() == Some(focused))
            })
    {
        ctx.request_clear_focus();
    }
    if let Some(id) = v.pointer.pending_focus.take() {
        ctx.request_focus(id, false);
    }
    Ok(changed)
}
