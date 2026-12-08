//! Intrinsic control sizing and the separate native list viewport.
use super::*;
use crate::native_select::{POPUP_OPTION_BLOCK_PADDING, POPUP_OPTION_MIN_HEIGHT, POPUP_ROWS};

fn popup_height_and_offset(ctx: &mut SceneCtx, owner: &Rect, preferred: f32) -> (f32, f64) {
    let anchor = owner.get_base();
    let below_anchor = f64::from(anchor.get_size().1);
    let Some((_, window_height)) = ctx.build_context().viewport_size() else {
        return (preferred, below_anchor);
    };
    let [_, tilt, _, scale_y, _, _] = anchor.world_transform().as_coeffs();
    if tilt != 0. || !scale_y.is_finite() || scale_y <= 0. {
        return (preferred, below_anchor);
    }

    // The popup paints inside the host's drawable area. Measure its anchor there before
    // picking a side, since a fixed offset can leave usable rows outside the client area.
    let window_height = f64::from(window_height);
    let bounds = anchor.world_bounds();
    let above = bounds.y0.clamp(0., window_height) / scale_y;
    let below = (window_height - bounds.y1).clamp(0., window_height) / scale_y;
    let desired = f64::from(preferred);
    if desired > below && above > below {
        let height = desired.min(above);
        (height as f32, -height)
    } else {
        (desired.min(below) as f32, below_anchor)
    }
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> NativeSelect<W> {
    pub(super) fn measure(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        // Native HTML select blurs when disabled. General gfx_ui controls may retain focus;
        // request the ordinary deferred transition here instead of clearing only palette state.
        if self.model.view().disabled.get_val()
            && ctx.build_context().focused_element() == Some(self.id())
        {
            ctx.request_clear_focus();
        }
        // The max-content node owns intrinsic width. Its final glyph viewport can have zero
        // height under the measurement host, so visible layout runs are not intrinsic metrics.
        let maximum = self.inner.measurement.get_base().get_size().0;
        let multiple = self.model.view().multiple.get_val();
        let maximum = maximum
            .max(if multiple && self.model.view().has_groups.get_val() {
                self.inner.group_measurement.get_base().get_size().0
            } else {
                0.
            })
            .max(if multiple && self.model.view().has_grouped.get_val() {
                self.inner.grouped_measurement.get_base().get_size().0
            } else {
                0.
            });
        let width = if multiple { maximum } else { maximum.ceil() };
        self.intrinsic.set_if_changed(Dimension::length(width));
        let (w, h) = self.inner.surface.get_base().get_size();
        self.list_width
            .set_if_changed(Dimension::length(if multiple {
                (w - 44.).max(0.)
            } else {
                w
            }));
        let open = self.model.view().open.get_val();
        let content = self.inner.list.content.get_base().get_size().1;
        let (expected, offset) = if multiple {
            ((h - 2.).max(0.), (11., 1.))
        } else {
            // The default native picker is a twenty-row listbox. It uses the owner's
            // normal font metrics and the same padding and minimum as the option rows.
            let row = (self.inner.measurement.get_line_height() + 2. * POPUP_OPTION_BLOCK_PADDING)
                .max(POPUP_OPTION_MIN_HEIGHT);
            let preferred = (content + 2.).clamp(8., row * POPUP_ROWS as f32 + 2.);
            let (height, y) = if open {
                popup_height_and_offset(ctx, self.inner.surface.as_ref(), preferred)
            } else {
                (preferred, f64::from(h))
            };
            (height, (0., y))
        };
        self.list_height.set_if_changed(Dimension::length(expected));
        let matrix = Affine::translate(offset);
        let changed = self.matrix.get_val() != matrix;
        self.matrix.set_if_changed(matrix);
        let viewport = self.inner.list.root.get_base().get_size().1;
        let viewport_ready = (multiple || open) && (viewport - expected).abs() < 0.03;
        let scrolled = if viewport_ready {
            let changed = self.model.layout_scroll(
                ctx.tree,
                self.inner.list.content.id(),
                f64::from(content),
                f64::from(if multiple {
                    viewport
                } else {
                    (viewport - 2.).max(0.)
                }),
                self.rows_dirty,
            )?;
            self.rows_dirty = false;
            changed
        } else {
            false
        };
        if viewport_ready || !open || multiple {
            self.rail.update(
                &mut self.inner.list.rail,
                open && !multiple,
                self.model.scroll().snapshot(),
            )?;
        }
        Ok(changed || scrolled)
    }
}
