//! Drive a captured Text selection through the committed scroll viewport.

use super::CodeBlockBody;
use crate::{
    direction::Direction,
    scroll_area::{
        ScrollArea, ScrollAreaSnapshot,
        nesting::{ScrollViewport, ScrollViewports},
    },
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Text, TextSelectionHandle},
    ids::ElementId,
    interaction::edge_auto_scroll::{EdgeAutoScroll, EdgeAutoScrollOptions},
    layout::LayoutTree,
    lib::peniko::kurbo::{Affine, Point, Rect, Vec2},
    scene::event_ctx::EventCtx,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

// Blink starts selection autoscroll in a 20 CSS pixel belt measured from the
// viewport's content edge, excluding the scrollbar gutter.
const EDGE: f64 = 20.0;

#[derive(Default)]
struct DragGeometry {
    pointer: Cell<Option<(f32, f32)>>,
    viewports: RefCell<Vec<ScrollViewport>>,
    ancestor_moved: Cell<bool>,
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

    fn boundary(self, end: bool) -> (f32, f32) {
        let world = self.transform * Point::new(0.0, if end { self.height + 1.0 } else { -1.0 });
        (world.x as f32, world.y as f32)
    }
}

impl DragGeometry {
    fn reveal(&self, apply: bool) -> anyhow::Result<bool> {
        let Some((x, y)) = self.pointer.get() else {
            return Ok(false);
        };
        let Some(source) = self.viewports.borrow().first().cloned() else {
            return Ok(false);
        };
        let metrics = source.context.snapshot()?;
        let pointer = source.inverse * Point::new(f64::from(x), f64::from(y));
        let Some(target) = pointer_target(pointer, metrics.viewport) else {
            return Ok(false);
        };
        let mut target_to_window = source.transform;
        let mut moved = false;
        for index in 0.. {
            let Some(viewport) = self.viewports.borrow().get(index).cloned() else {
                break;
            };
            let relative = viewport.inverse * target_to_window;
            let local = relative.transform_rect_bbox(target);
            let metrics = viewport.context.snapshot()?;
            let (dx, dy) = reveal_delta(local, metrics);
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            if !apply {
                return Ok(true);
            }
            let (x, y) = viewport.context.scroll_by(dx, dy)?;
            if x != 0.0 || y != 0.0 {
                moved = true;
                if index > 0 {
                    self.ancestor_moved.set(true);
                }
                // Propagate what remains of this same reveal rectangle. Convert the
                // consumed native offset back to a physical vector in the local frame.
                let sign = inline_sign(metrics.direction);
                let consumed = Vec2::new(-f64::from(x) * sign, -f64::from(y));
                target_to_window = viewport.transform * Affine::translate(consumed) * relative;
            }
        }
        Ok(moved)
    }

    fn outside_code(&self, point: (f32, f32)) -> anyhow::Result<Option<bool>> {
        if !self.ancestor_moved.get() {
            return Ok(None);
        }
        let viewports = self.viewports.borrow();
        let Some(source) = viewports.first() else {
            return Ok(None);
        };
        let metrics = source.context.snapshot()?;
        let local = source.inverse * Point::new(f64::from(point.0), f64::from(point.1));
        // When ancestor scrolling moves the entire source beyond the pointer, the
        // drag has passed the source element, so extend to its text boundary.
        if local.y < 0.0 || local.y >= f64::from(metrics.viewport.1) {
            return Ok(Some(local.y >= 0.0));
        }
        if local.x < 0.0 || local.x >= f64::from(metrics.viewport.0) {
            return Ok(Some(
                (local.x >= 0.0) == (metrics.direction == Direction::Ltr),
            ));
        }
        Ok(None)
    }
}

fn pointer_target(pointer: Point, viewport: (f32, f32)) -> Option<Rect> {
    let axis = |point: f64, extent: f32| {
        if point < EDGE {
            point.round() - EDGE
        } else if point > f64::from(extent) - EDGE {
            point.round() + EDGE
        } else {
            point.round()
        }
    };
    if !pointer.x.is_finite() || !pointer.y.is_finite() || viewport.0 <= 0.0 || viewport.1 <= 0.0 {
        return None;
    }
    let x = axis(pointer.x, viewport.0);
    let y = axis(pointer.y, viewport.1);
    Some(Rect::new(x, y, x + 1.0, y + 1.0))
}

fn inline_sign(direction: Direction) -> f64 {
    if direction == Direction::Rtl {
        -1.0
    } else {
        1.0
    }
}

fn reveal_delta(target: Rect, metrics: ScrollAreaSnapshot) -> (f32, f32) {
    let alignment = |start: f64, end: f64, extent: f32| {
        if !start.is_finite() || !end.is_finite() || extent <= 0.0 {
            0.0
        } else if start < 0.0 {
            start
        } else {
            (end - f64::from(extent)).max(0.0)
        }
    };
    let (max_x, max_y) = metrics.maximum();
    let clamp = |delta: f64, offset: f32, maximum: f32| {
        (f64::from(offset) + delta).clamp(0.0, f64::from(maximum)) as f32 - offset
    };
    (
        clamp(
            alignment(target.x0, target.x1, metrics.viewport.0) * inline_sign(metrics.direction),
            metrics.offset.0,
            max_x,
        ),
        clamp(
            alignment(target.y0, target.y1, metrics.viewport.1),
            metrics.offset.1,
            max_y,
        ),
    )
}

#[derive(Clone)]
pub(super) struct SelectionDragScroll {
    driver: EdgeAutoScroll,
    geometry: Rc<DragGeometry>,
    viewports: Weak<ScrollViewports>,
    selection: TextSelectionHandle,
    viewport: ElementId,
}

impl SelectionDragScroll {
    pub fn new(
        ctx: &mut BuildContext,
        area: &mut ScrollArea<CodeBlockBody>,
    ) -> gfx_ui::errors::Result<Self> {
        let viewport = &area.inner.viewport;
        let text = &mut area.inner.content.inner.text;
        text.selectable(ctx)?;
        let selection = text.selection_handle();
        let geometry = Rc::new(DragGeometry::default());
        let live = geometry.clone();
        let driver = EdgeAutoScroll::build(
            ctx,
            text.as_ref(),
            EdgeAutoScrollOptions::default().area(viewport.as_ref()),
            move |x, y| {
                if x != 0.0 || y != 0.0 {
                    live.reveal(true)?;
                }
                Ok(())
            },
        );
        let value = Self {
            driver,
            geometry,
            viewports: ScrollViewports::window(ctx),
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
        let Some(origin) = ctx.global_pos(self.viewport) else {
            self.stop();
            return Ok(());
        };
        self.geometry.pointer.set(Some(point));
        self.collect(ctx.build_context()?.tree)?;
        self.extend_at(point, false)?;
        if self.geometry.reveal(false)? {
            // The native driver supplies cadence. The reveal rectangle carries the
            // real pointer and consumed distances in each viewport's own frame.
            self.driver.update(ctx, origin)
        } else {
            self.driver.cancel();
            Ok(())
        }
    }

    pub fn stop(&self) {
        self.geometry.pointer.set(None);
        self.geometry.ancestor_moved.set(false);
        self.geometry.viewports.borrow_mut().clear();
        self.driver.cancel();
    }

    fn collect(&self, tree: &LayoutTree) -> anyhow::Result<()> {
        if let Some(viewports) = self.viewports.upgrade() {
            viewports.collect(
                tree,
                self.viewport,
                &mut self.geometry.viewports.borrow_mut(),
            )?;
        }
        Ok(())
    }

    fn extend_at(&self, point: (f32, f32), tick: bool) -> anyhow::Result<()> {
        if let Some(lines) = self.geometry.text.get() {
            let point = match self.geometry.outside_code(point)? {
                Some(end) => Some(lines.boundary(end)),
                None => lines.nearest_line(point).or(tick.then_some(point)),
            };
            if let Some((x, y)) = point {
                self.selection.extend_to(x, y);
            }
        }
        Ok(())
    }

    pub fn project(&self, tree: &LayoutTree, text: &Text) -> anyhow::Result<()> {
        let height = f64::from(text.get_size().1);
        let lines = TextLines {
            transform: text.get_base().world_transform(),
            height,
            line_half: f64::from(text.get_line_height()).min(height) / 2.0,
        };
        self.geometry.text.set(Some(lines));
        let ticked = self.driver.take_tick_position().is_some();
        if let Some(point) = self.geometry.pointer.get() {
            self.collect(tree)?;
            // The captured pointer has not moved. Refresh its active glyph against the
            // translated Text presentation, preserving the selection's original anchor.
            if ticked {
                self.extend_at(point, true)?;
                if !self.geometry.reveal(false)? {
                    self.driver.cancel();
                }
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
        let target =
            |x, width| pointer_target(Point::new(x, 50.0), (width, 100.0)).map(|rect| rect.x0);
        assert_eq!(target(20.0, 100.0), Some(20.0));
        assert_eq!(target(80.0, 100.0), Some(80.0));
        assert_eq!(target(92.0, 100.0), Some(112.0));
        assert_eq!(target(8.0, 100.0), Some(-12.0));
        assert_eq!(target(130.0, 100.0), Some(150.0));
        assert_eq!(target(-30.0, 100.0), Some(-50.0));
        assert_eq!(target(12.0, 30.0), Some(-8.0));
        assert_eq!(target(24.0, 30.0), Some(44.0));
        assert_eq!(target(22.0, 0.0), None);
        assert_eq!(target(f64::NAN, 100.0), None);
    }

    #[test]
    fn reveal_uses_local_geometry_and_only_available_scroll_travel() {
        let pointer = Affine::scale(0.5) * Point::new(204.0, 12.0);
        let target = pointer_target(pointer, (100.0, 100.0)).unwrap();
        let mut metrics = ScrollAreaSnapshot {
            viewport: (100.0, 100.0),
            content: (140.0, 200.0),
            offset: (38.0, 1.0),
            direction: Direction::Ltr,
        };
        assert_eq!(reveal_delta(target, metrics), (2.0, -1.0));
        metrics.offset = (40.0, 0.0);
        assert_eq!(reveal_delta(target, metrics), (0.0, 0.0));
        metrics.direction = Direction::Rtl;
        assert_eq!(reveal_delta(target, metrics), (-23.0, 0.0));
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
