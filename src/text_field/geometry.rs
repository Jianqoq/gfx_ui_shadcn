//! Caret/IME geometry and editing viewport scrolling.
use super::{Editor, Mode};
use gfx_ui::{
    ids::ElementId,
    lib::peniko::kurbo::Affine,
    platform::{PhysicalPosition, PhysicalSize},
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::rc::Rc;

fn horizontal_scroll_bounds(width: f32, text_left: f32, text_width: f32) -> (f32, f32) {
    if text_left == 0. {
        // Preserve the ordinary editor's clearance at the caret end of a left-aligned line.
        return (0., (text_width - width + 2.).max(0.));
    }
    (text_left.min(0.), (text_left + text_width - width).max(0.))
}

pub(super) struct Geometry {
    pub(super) model: Rc<Editor>,
    pub(super) viewport: ElementId,
    pub(super) content: ElementId,
    pub(super) measure: ElementId,
    pub(super) caret: StateCell<Affine>,
    pub(super) height: StateCell<f32>,
    pub(super) scroll: StateCell<f32>,
}
impl Geometry {
    pub(super) fn update<E>(&self, e: &mut EventCtx<E>) -> anyhow::Result<()> {
        self.position(e, true)
    }

    pub(super) fn layout<E>(&self, e: &mut EventCtx<E>) -> anyhow::Result<()> {
        let viewport = e.size(self.viewport)?;
        if viewport.0 > 0.0 && viewport.1 > 0.0 {
            let (minimum, maximum) = self.scroll_bounds(e, viewport)?;
            self.scroll
                .set_if_changed(self.scroll.get_val().clamp(minimum, maximum));
        }
        self.update(e)
    }

    pub(super) fn moved<E>(&self, e: &mut EventCtx<E>) -> anyhow::Result<()> {
        self.position(e, false)
    }

    pub(super) fn scroll_by<E>(&self, e: &mut EventCtx<E>, delta: f32) -> anyhow::Result<f32> {
        if !delta.is_finite() || self.model.state.disabled.get_val() {
            return Ok(0.0);
        }
        let size = e.size(self.viewport)?;
        if size.0 <= 0.0 || size.1 <= 0.0 {
            return Ok(0.0);
        }
        let previous = self.scroll.get_val();
        let (minimum, maximum) = self.scroll_bounds(e, size)?;
        let next = (previous + delta).clamp(minimum, maximum);
        if next != previous {
            self.scroll.set(next);
            self.moved(e)?;
        }
        Ok(next - previous)
    }

    fn scroll_bounds<E>(
        &self,
        e: &EventCtx<E>,
        (width, height): (f32, f32),
    ) -> anyhow::Result<(f32, f32)> {
        let (content_width, content_height) = e.size(self.measure)?;
        Ok(match self.model.mode {
            // Text may be right-aligned and overflow before the viewport's left edge.
            // Use the untransformed origin of the text child so bounds never depend on scroll.
            Mode::SingleLine | Mode::Typed(_) => {
                let text_left = e.taffy_layout(self.measure)?.location.x;
                horizontal_scroll_bounds(width, text_left, content_width)
            }
            Mode::Multiline => (0., (content_height - height).max(0.)),
        })
    }

    fn position<E>(&self, e: &mut EventCtx<E>, reveal: bool) -> anyhow::Result<()> {
        if !self.model.focused.get_val() || self.model.state.disabled.get_val() {
            return Ok(());
        }
        let Some((vx, vy)) = e.global_pos(self.viewport) else {
            return Ok(());
        };
        let Some((cx, cy)) = e.global_pos(self.content) else {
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
        // The world caret and the committed content origin include the same transform.
        // Recover its content-local coordinates before applying the pending scroll offset.
        let x = x + 1.0 - cx;
        let y = y - cy;
        let (start, end, length) = match self.model.mode {
            Mode::SingleLine | Mode::Typed(_) => (x, x + 1.0, width),
            Mode::Multiline => (y, y + height, viewport_height),
        };
        let mut next = self.scroll.get_val();
        if reveal {
            let (minimum, maximum) = self.scroll_bounds(e, (width, viewport_height))?;
            next = if start < next {
                start
            } else if end > next + length {
                (end - length).min(start)
            } else {
                next
            }
            .clamp(minimum, maximum);
            self.scroll.set_if_changed(next);
        }
        let (x, y) = match self.model.mode {
            Mode::SingleLine | Mode::Typed(_) => ((x - next).clamp(0.0, (width - 1.0).max(0.0)), y),
            Mode::Multiline => (x, y - next),
        };
        self.caret
            .set_if_changed(Affine::translate((f64::from(x), f64::from(y))));
        self.height.set_if_changed(height);
        e.set_ime_cursor_area(
            PhysicalPosition::new(
                f64::from(vx + x),
                f64::from(vy + y.clamp(0.0, (viewport_height - height).max(0.0))),
            ),
            PhysicalSize::new(1.0, f64::from(height)),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::horizontal_scroll_bounds;

    #[test]
    fn single_line_scroll_includes_the_physical_overflow_on_either_side() {
        assert_eq!(horizontal_scroll_bounds(100., 0., 150.), (0., 52.));
        assert_eq!(horizontal_scroll_bounds(100., -50., 150.), (-50., 0.));
        assert_eq!(horizontal_scroll_bounds(100., 68., 32.), (0., 0.));
    }
}
