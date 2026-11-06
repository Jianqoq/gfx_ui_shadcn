//! Caret/IME geometry and single-line viewport scrolling.
use super::{Editor, Mode};
use gfx_ui::{
    ids::ElementId,
    lib::peniko::kurbo::Affine,
    platform::{PhysicalPosition, PhysicalSize},
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::rc::Rc;
pub(super) struct Geometry {
    pub(super) model: Rc<Editor>,
    pub(super) viewport: ElementId,
    pub(super) caret: StateCell<Affine>,
    pub(super) height: StateCell<f32>,
    pub(super) scroll: StateCell<f32>,
}
impl Geometry {
    pub(super) fn update<E>(&self, e: &mut EventCtx<E>) -> anyhow::Result<()> {
        if !self.model.focused.get_val() || self.model.state.disabled.get_val() {
            return Ok(());
        }
        let Some((vx, vy)) = e.global_pos(self.viewport) else {
            return Ok(());
        };
        let (width, viewport_height) = e.size(self.viewport)?;
        // A retained editor can be hidden during the same layout transaction that transfers
        // focus. A collapsed viewport cannot reveal the caret; scrolling it on every retry
        // keeps invalidating that transaction before Blur and the new focus can commit.
        if width <= 0.0 || viewport_height <= 0.0 {
            return Ok(());
        }
        let Some((x, y, _, height)) = self
            .model
            .handle
            .selection()
            .caret_rect(self.model.handle.line_height(), 1.0)
        else {
            return Ok(());
        };
        let mut x = x + 1.0 - vx;
        if self.model.mode == Mode::SingleLine {
            let previous = self.scroll.get_val();
            let next = if x < 0.0 {
                (previous + x).max(0.0)
            } else if x > width - 1.0 {
                (previous + x - width + 1.0).max(0.0)
            } else {
                previous
            };
            self.scroll.set_if_changed(next);
            x = (x + previous - next).clamp(0.0, (width - 1.0).max(0.0));
        }
        self.caret
            .set_if_changed(Affine::translate((f64::from(x), f64::from(y - vy))));
        self.height.set_if_changed(height);
        e.set_ime_cursor_area(
            PhysicalPosition::new(f64::from(vx + x), f64::from(y)),
            PhysicalSize::new(1.0, f64::from(height)),
        )?;
        Ok(())
    }
}
