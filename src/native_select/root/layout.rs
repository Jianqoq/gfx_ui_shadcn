//! Intrinsic control sizing and the separate native list viewport.
use super::*;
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
        let content = self.inner.list.content.get_base().get_size().1;
        let expected = if multiple {
            (h - 2.).max(0.)
        } else {
            (content + 2.).clamp(8., 300.)
        };
        self.list_height.set_if_changed(Dimension::length(expected));
        let matrix = if multiple {
            Affine::translate((11., 1.))
        } else {
            Affine::translate((0., f64::from(h)))
        };
        let changed = self.matrix.get_val() != matrix;
        self.matrix.set_if_changed(matrix);
        let visible = multiple || self.model.view().open.get_val();
        let viewport = self.inner.list.root.get_base().get_size().1;
        let scrolled = if visible && (viewport - expected).abs() < 0.03 {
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
        Ok(changed || scrolled)
    }
}
