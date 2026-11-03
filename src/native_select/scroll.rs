//! One native listbox viewport moves prepared rows without changing their layout or labels.
use gfx_ui::{ids::ElementId, layout::LayoutTree, lib::peniko::kurbo::Affine, var::StateCell};
use std::cell::{Cell, RefCell};
pub(super) const LINE_STEP: f64 = 40.;
/// Committed list viewport metrics in logical pixels; reading them does not trigger layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeSelectScrollSnapshot {
    pub offset: f64,
    pub content_extent: f64,
    pub viewport_extent: f64,
}
#[derive(Clone, Copy)]
struct Row {
    id: ElementId,
    top: f64,
    height: f64,
}
#[derive(Default)]
pub(super) struct Scroll {
    pub matrix: StateCell<Affine>,
    metrics: Cell<NativeSelectScrollSnapshot>,
    rows: RefCell<Vec<Row>>,
    pending: Cell<Option<ElementId>>,
}
impl Scroll {
    pub fn retire(&self) {
        self.rows.borrow_mut().clear();
        self.pending.set(None);
    }
    pub fn snapshot(&self) -> NativeSelectScrollSnapshot {
        self.metrics.get()
    }
    pub fn request(&self, id: Option<ElementId>) {
        self.pending.set(id);
    }
    pub fn set_top(&self, top: f64) -> anyhow::Result<bool> {
        anyhow::ensure!(
            top.is_finite(),
            "Native Select scroll offset must be finite"
        );
        let mut metrics = self.metrics.get();
        // Native HTML listboxes expose integer logical scroll positions, including at 1.25x/2x.
        let top = top.round().clamp(
            0.,
            (metrics.content_extent - metrics.viewport_extent).max(0.),
        );
        if metrics.offset == top {
            return Ok(false);
        }
        metrics.offset = top;
        self.metrics.set(metrics);
        self.matrix.set_if_changed(Affine::translate((0., -top)));
        Ok(true)
    }
    pub fn move_by(&self, delta: f64) -> anyhow::Result<f64> {
        anyhow::ensure!(
            delta.is_finite(),
            "Native Select scroll delta must be finite"
        );
        let before = self.metrics.get().offset;
        self.set_top(before + delta)?;
        Ok(self.metrics.get().offset - before)
    }
    pub fn layout(
        &self,
        tree: &LayoutTree,
        body: ElementId,
        ids: impl Iterator<Item = ElementId>,
        content: f64,
        viewport: f64,
        dirty: bool,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            [content, viewport]
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.),
            "Invalid Native Select viewport"
        );
        if dirty {
            let mut rows = Vec::new();
            for id in ids {
                let item = tree.node(id)?;
                let height = f64::from(item.layout().size.height);
                let mut top = 0.;
                for ancestor in item.ancestors() {
                    if ancestor.id() == body {
                        // Hidden options have empty scroll bounds. Typeahead still selects them,
                        // so revealing them returns to the origin; missing/retired rows are ignored.
                        rows.push(Row {
                            id,
                            top: if height == 0. { 0. } else { top },
                            height,
                        });
                        break;
                    }
                    top += f64::from(ancestor.layout().location.y);
                }
            }
            self.rows.replace(rows);
        }
        let before = self.metrics.get().offset;
        self.metrics.set(NativeSelectScrollSnapshot {
            offset: before,
            content_extent: content.max(viewport).round(),
            viewport_extent: viewport.round(),
        });
        self.set_top(before)?;
        if let Some(id) = self.pending.take()
            && let Some(row) = self.rows.borrow().iter().find(|r| r.id == id).copied()
        {
            let metrics = self.metrics.get();
            let bottom = row.top + row.height;
            let end = metrics.offset + metrics.viewport_extent;
            let next = if row.top < metrics.offset && bottom > end {
                metrics.offset
            } else if row.top < metrics.offset {
                if row.height <= metrics.viewport_extent {
                    row.top
                } else {
                    bottom - metrics.viewport_extent
                }
            } else if bottom > end {
                if row.height >= metrics.viewport_extent {
                    row.top
                } else {
                    bottom - metrics.viewport_extent
                }
            } else {
                metrics.offset
            };
            self.set_top(next)?;
        }
        Ok(before != self.metrics.get().offset)
    }
}
