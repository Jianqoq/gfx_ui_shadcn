//! Intrinsic control sizing and the separate native list viewport.
use super::*;
use crate::{
    native_select::{
        CONTROL_PADDING_LEFT, CONTROL_PADDING_RIGHT, GROUP_LABEL_PADDING, OPTION_INLINE_PADDING,
        PICKER_BORDER, POPUP_OPTION_BLOCK_PADDING, POPUP_OPTION_MIN_HEIGHT, POPUP_ROWS,
    },
    scrollbar_chrome,
};

fn popup_height_and_offset(owner: &Rect, preferred: f32, window: Option<f32>) -> (f32, f64) {
    let anchor = owner.get_base();
    let below_anchor = f64::from(anchor.get_size().1);
    let Some(window_height) = window else {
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

fn popup_width_and_offset(
    owner: &Rect,
    preferred: f32,
    rtl: bool,
    window: Option<f32>,
) -> (f32, f64) {
    let anchor = owner.get_base();
    let fallback = (
        preferred,
        if rtl {
            f64::from(anchor.get_size().0 - preferred)
        } else {
            0.
        },
    );
    let Some(window_width) = window else {
        return fallback;
    };
    let [scale_x, tilt, skew, _, _, _] = anchor.world_transform().as_coeffs();
    if tilt != 0. || skew != 0. || !scale_x.is_finite() || scale_x <= 0. {
        return fallback;
    }
    let work_width = f64::from(window_width);
    let width = f64::from(preferred).min(work_width / scale_x);
    let physical_width = width * scale_x;
    let anchor = anchor.world_bounds();
    let end_aligned = anchor.x1 - physical_width;
    let left_aligned = anchor.x0;
    let origin = if end_aligned >= 0. && (rtl || left_aligned + physical_width > work_width) {
        end_aligned
    } else {
        left_aligned
    };
    // The native host clips its portal pass to this drawable client area.
    let origin = origin.clamp(0., (work_width - physical_width).max(0.));
    (width as f32, (origin - anchor.x0) / scale_x)
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> NativeSelect<W> {
    pub(super) fn measure(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        // Native HTML select blurs when disabled. General gfx_ui controls may retain focus;
        // request the ordinary deferred transition here instead of clearing only palette state.
        let view = self.model.view();
        if view.disabled.get_val() && ctx.build_context().focused_element() == Some(self.id()) {
            ctx.request_clear_focus();
        }
        // The max-content node owns intrinsic width. Its final glyph viewport can have zero
        // height under the measurement host, so visible layout runs are not intrinsic metrics.
        let owner_text = self.inner.measurement.get_base().get_size().0;
        let group_label = self.inner.group_measurement.get_base().get_size().0;
        let grouped = self.inner.grouped_measurement.get_base().get_size().0;
        let multiple = view.multiple.get_val();
        let intrinsic = if multiple {
            owner_text
                .max(if view.has_groups.get_val() {
                    group_label
                } else {
                    0.
                })
                .max(if view.has_grouped.get_val() {
                    grouped
                } else {
                    0.
                })
        } else {
            owner_text.ceil()
        };
        self.intrinsic.set_if_changed(Dimension::length(intrinsic));
        let (w, h) = self.inner.surface.get_base().get_size();
        let open = view.open.get_val();
        let content = self.inner.list.content.get_base().get_size().1;
        let border = 2. * PICKER_BORDER;
        let (width, height, offset) = if multiple {
            (
                (w - CONTROL_PADDING_LEFT - CONTROL_PADDING_RIGHT - border).max(0.),
                (h - border).max(0.),
                (
                    f64::from(CONTROL_PADDING_LEFT + PICKER_BORDER),
                    f64::from(PICKER_BORDER),
                ),
            )
        } else {
            // The default native picker is a twenty-row listbox. It uses the owner's
            // normal font metrics and the same padding and minimum as the option rows.
            let row = (self.inner.measurement.get_line_height() + 2. * POPUP_OPTION_BLOCK_PADDING)
                .max(POPUP_OPTION_MIN_HEIGHT);
            let full_height = content + border;
            let preferred = full_height.clamp(8., row * POPUP_ROWS as f32 + border);
            if open {
                let (window_width, window_height) = ctx.build_context().viewport_size().unzip();
                let (height, y) =
                    popup_height_and_offset(self.inner.surface.as_ref(), preferred, window_height);
                let rtl = view.direction.get_val().is_rtl();
                let plain = if view.popup_measure.get_ref().is_some() {
                    self.inner.popup_measurement.get_base().get_size().0
                } else {
                    owner_text
                };
                let text = plain
                    .max(if view.has_groups.get_val() {
                        group_label - 2. * GROUP_LABEL_PADDING
                    } else {
                        0.
                    })
                    .max(if view.has_grouped.get_val() {
                        grouped
                    } else {
                        0.
                    });
                let start = if rtl {
                    CONTROL_PADDING_RIGHT
                } else {
                    CONTROL_PADDING_LEFT
                };
                let natural_width = text.ceil() + start + OPTION_INLINE_PADDING + border;
                let width = if full_height > preferred {
                    (natural_width + scrollbar_chrome::GUTTER).max(w)
                } else if content > (height - border).max(0.) {
                    // A shorter work area can introduce a rail even before the row cap.
                    natural_width.max(w) + scrollbar_chrome::GUTTER
                } else {
                    natural_width.max(w)
                };
                let (width, x) =
                    popup_width_and_offset(self.inner.surface.as_ref(), width, rtl, window_width);
                (width, height, (x, y))
            } else {
                (w, preferred, (0., f64::from(h)))
            }
        };
        self.list_width.set_if_changed(Dimension::length(width));
        self.list_height.set_if_changed(Dimension::length(height));
        let matrix = Affine::translate(offset);
        let changed = self.matrix.get_val() != matrix;
        self.matrix.set_if_changed(matrix);
        let (actual_width, viewport) = self.inner.list.root.get_base().get_size();
        let viewport_ready = (multiple || open)
            && (actual_width - width).abs() < 0.03
            && (viewport - height).abs() < 0.03;
        let scrolled = if viewport_ready {
            let changed = self.model.layout_scroll(
                ctx.tree,
                self.inner.list.content.id(),
                f64::from(content),
                f64::from(if multiple {
                    viewport
                } else {
                    (viewport - border).max(0.)
                }),
                self.rows_dirty,
            )?;
            self.rows_dirty = false;
            changed
        } else {
            false
        };
        let list = &mut self.inner.list;
        list.cursor
            .locate(ctx, list.content.id(), self.model.outlined_option())?;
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
