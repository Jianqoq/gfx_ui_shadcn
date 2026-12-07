//! Drive a captured Text selection through the committed scroll viewport.

use super::CodeBlockBody;
use crate::{
    direction::Direction,
    scroll_area::{ScrollArea, ScrollAreaContext, ScrollAreaSnapshot},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Text, TextSelectionHandle},
    ids::ElementId,
    interaction::edge_auto_scroll::{EdgeAutoScroll, EdgeAutoScrollOptions},
    lib::peniko::kurbo::{Affine, Point},
    scene::event_ctx::EventCtx,
};
use std::{cell::Cell, rc::Rc};

// Blink starts selection autoscroll in a 20 CSS pixel belt measured from the
// viewport's content edge, excluding the scrollbar gutter.
const EDGE: f64 = 20.0;

#[derive(Default)]
struct DragGeometry {
    pointer: Cell<Option<(f32, f32)>>,
    viewport_inverse: Cell<Affine>,
    text: Cell<Option<TextLines>>,
}

#[derive(Clone, Copy)]
struct TextLines {
    transform: Affine,
    height: f64,
    line_half: f64,
}

impl TextLines {
    fn nearest_line(self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        if self.line_half <= 0.0 {
            return None;
        }
        let mut local = self.transform.inverse() * Point::new(f64::from(x), f64::from(y));
        // Text's general hit policy uses the end of the buffer below the final row.
        // A code viewport keeps the pointer's column when the drag reaches its padding.
        if local.y < 0.0 {
            local.y = self.line_half;
        } else if local.y >= self.height {
            local.y = self.height - self.line_half;
        } else {
            return None;
        }
        let world = self.transform * local;
        Some((world.x as f32, world.y as f32))
    }
}

impl DragGeometry {
    fn displacement(&self, metrics: ScrollAreaSnapshot) -> (f32, f32) {
        let Some((x, y)) = self.pointer.get() else {
            return (0.0, 0.0);
        };
        let local = self.viewport_inverse.get() * Point::new(f64::from(x), f64::from(y));
        let (max_x, max_y) = metrics.maximum();
        let horizontal = reveal_step(local.x, metrics.viewport.0);
        let horizontal = if metrics.direction == Direction::Rtl {
            -horizontal
        } else {
            horizontal
        };
        (
            horizontal.clamp(-metrics.offset.0, max_x - metrics.offset.0),
            reveal_step(local.y, metrics.viewport.1)
                .clamp(-metrics.offset.1, max_y - metrics.offset.1),
        )
    }
}

fn reveal_step(point: f64, extent: f32) -> f32 {
    let extent = f64::from(extent);
    if !point.is_finite() || extent <= 0.0 {
        0.0
    } else if point < EDGE {
        (point.round() - EDGE).min(0.0) as f32
    } else if point > extent - EDGE {
        (point.round() + EDGE + 1.0 - extent).max(0.0) as f32
    } else {
        0.0
    }
}

#[derive(Clone)]
pub(super) struct SelectionDragScroll {
    driver: EdgeAutoScroll,
    geometry: Rc<DragGeometry>,
    scroll: ScrollAreaContext,
    selection: TextSelectionHandle,
    viewport: ElementId,
}

impl SelectionDragScroll {
    pub fn new(
        ctx: &mut BuildContext,
        area: &mut ScrollArea<CodeBlockBody>,
    ) -> gfx_ui::errors::Result<Self> {
        let scroll = area.context();
        let viewport = &area.inner.viewport;
        let text = &mut area.inner.content.inner.text;
        text.selectable(ctx)?;
        let selection = text.selection_handle();
        let geometry = Rc::new(DragGeometry::default());
        let live = geometry.clone();
        let model = scroll.clone();
        let driver = EdgeAutoScroll::build(
            ctx,
            text.as_ref(),
            EdgeAutoScrollOptions::default().area(viewport.as_ref()),
            move |x, y| {
                if x != 0.0 || y != 0.0 {
                    // A sample reveals the one-pixel rect beyond the pointer in the belt's
                    // direction. The shared driver owns cadence and capture; its velocity
                    // is for drag-and-drop, while Text follows the source reveal distance.
                    let (dx, dy) = live.displacement(model.snapshot()?);
                    model.scroll_by(dx, dy)?;
                }
                Ok(())
            },
        );
        let value = Self {
            driver,
            geometry,
            scroll,
            selection,
            viewport: viewport.id(),
        };
        let drag = value.clone();
        text.on_drag_started(ctx, move |event| {
            let point = (event.event.x, event.event.y);
            drag.update(event, point)
        });
        let drag = value.clone();
        text.on_drag(ctx, move |event| {
            let point = (event.event.x, event.event.y);
            drag.update(event, point)
        });
        let drag = value.clone();
        text.on_drag_ended(ctx, move |_| {
            drag.stop();
            Ok(())
        });
        let drag = value.clone();
        text.on_blurred(ctx, move |_| {
            drag.stop();
            Ok(())
        });
        Ok(value)
    }

    fn update<E>(&self, ctx: &mut EventCtx<E>, point: (f32, f32)) -> anyhow::Result<()> {
        if let Some((x, y)) = self
            .geometry
            .text
            .get()
            .and_then(|text| text.nearest_line(point))
        {
            self.selection.extend_to(x, y);
        }
        let Some(origin) = ctx.global_pos(self.viewport) else {
            self.stop();
            return Ok(());
        };
        self.geometry.pointer.set(Some(point));
        let metrics = self.scroll.snapshot()?;
        let (dx, dy) = self.geometry.displacement(metrics);
        if dx == 0.0 && dy == 0.0 {
            self.stop();
            return Ok(());
        }
        // Arm only the axes that can still scroll. Projection below uses the physical
        // pointer separately, including when a very narrow viewport's belts overlap.
        let gate = |delta: f32, extent: f32| {
            if delta < 0.0 {
                0.0
            } else if delta > 0.0 {
                extent
            } else {
                extent / 2.0
            }
        };
        self.driver.update(
            ctx,
            (
                origin.0 + gate(dx, metrics.viewport.0),
                origin.1 + gate(dy, metrics.viewport.1),
            ),
        )
    }

    pub fn stop(&self) {
        self.geometry.pointer.set(None);
        self.driver.cancel();
    }

    pub fn project(&self, viewport: &impl Widget, text: &Text) -> anyhow::Result<()> {
        self.geometry
            .viewport_inverse
            .set(viewport.get_base().world_transform().inverse());
        let height = f64::from(text.get_size().1);
        let lines = TextLines {
            transform: text.get_base().world_transform(),
            height,
            line_half: f64::from(text.get_line_height()).min(height) / 2.0,
        };
        self.geometry.text.set(Some(lines));
        if self.driver.take_tick_position().is_some()
            && let Some(point) = self.geometry.pointer.get()
        {
            // The captured pointer has not moved. Refresh its active glyph against the
            // translated Text presentation, preserving the selection's original anchor.
            let (x, y) = lines.nearest_line(point).unwrap_or(point);
            self.selection.extend_to(x, y);
            if self.geometry.displacement(self.scroll.snapshot()?) == (0.0, 0.0) {
                self.stop();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_reveals_the_pointer_rect_only_from_the_content_belt() {
        assert_eq!(reveal_step(20.0, 100.0), 0.0);
        assert_eq!(reveal_step(80.0, 100.0), 0.0);
        assert_eq!(reveal_step(92.0, 100.0), 13.0);
        assert_eq!(reveal_step(8.0, 100.0), -12.0);
        assert_eq!(reveal_step(130.0, 100.0), 51.0);
        assert_eq!(reveal_step(-30.0, 100.0), -50.0);
        assert_eq!(reveal_step(12.0, 30.0), -8.0);
        assert_eq!(reveal_step(24.0, 30.0), 15.0);
        assert_eq!(reveal_step(22.0, 0.0), 0.0);
    }

    #[test]
    fn reveal_uses_local_geometry_and_only_available_scroll_travel() {
        let drag = DragGeometry {
            pointer: Cell::new(Some((204.0, 12.0))),
            viewport_inverse: Cell::new(Affine::scale(0.5)),
            text: Cell::new(None),
        };
        let mut metrics = ScrollAreaSnapshot {
            viewport: (100.0, 100.0),
            content: (140.0, 200.0),
            offset: (38.0, 1.0),
            direction: Direction::Ltr,
        };
        assert_eq!(drag.displacement(metrics), (2.0, -1.0));
        metrics.offset = (40.0, 0.0);
        assert_eq!(drag.displacement(metrics), (0.0, 0.0));
        metrics.direction = Direction::Rtl;
        assert_eq!(drag.displacement(metrics), (-23.0, 0.0));
        drag.viewport_inverse.set(Affine::scale(0.0).inverse());
        assert_eq!(drag.displacement(metrics), (0.0, 0.0));
    }

    #[test]
    fn outside_the_text_preserves_the_inline_coordinate_on_the_nearest_row() {
        let lines = TextLines {
            transform: Affine::translate((10.0, 20.0)),
            height: 100.0,
            line_half: 10.0,
        };
        assert_eq!(lines.nearest_line((42.0, 9.0)), Some((42.0, 30.0)));
        assert_eq!(lines.nearest_line((42.0, 120.0)), Some((42.0, 110.0)));
        assert_eq!(lines.nearest_line((42.0, 94.0)), None);
    }
}
