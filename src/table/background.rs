//! Background positioning follows the column; its painted area follows each originating cell.
use super::context::{self, Kind};
use crate::{
    bindings::Bindings,
    owner::on_native_retire,
    part_index::{PreparedRevision, Reading},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{CanvasScene, CanvasView},
    ids::ElementId,
    interaction::PointerEvents,
    layout::{LayoutTree, StyleExt},
    lib::peniko::kurbo::Rect,
    prelude::*,
    rendering::backend::{Canvas, Radius},
    utils::brush::to_tileink_brush,
    var::{Derived, State, VarArg},
};
use std::{
    cell::Cell,
    collections::HashMap,
    rc::{Rc, Weak},
};

type Brushes = HashMap<ElementId, Brush>;

#[derive(Default)]
struct Registry(State<Brushes>);

fn publish(registry: &Weak<Registry>, id: ElementId, brush: Brush) {
    let Some(registry) = registry.upgrade() else {
        return;
    };
    let mut brush = Some(brush);
    if matches!(brush, Some(Brush::Solid(color)) if color.a == 0) {
        brush = None;
    }
    if registry.0.get_ref().get(&id) == brush.as_ref() {
        return;
    }
    registry.0.update(|brushes| match brush {
        Some(brush) => brushes.insert(id, brush),
        None => brushes.remove(&id),
    });
}

pub(super) struct Source {
    id: ElementId,
    registry: Weak<Registry>,
    bindings: Bindings,
}

impl Source {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let id = owner.id();
        let registry = ctx.window_shared(Registry::default);
        let retired = registry.clone();
        let bindings = Bindings::default();
        bindings.attach(ctx, id)?;
        on_native_retire(ctx, owner, move || {
            publish(&retired, id, Color::TRANSPARENT.into())
        })?;
        Ok(Self {
            id,
            registry,
            bindings,
        })
    }

    pub fn bind(&self, value: VarArg<'_, Brush>) {
        self.bindings.clear();
        let (source, derived) = match value {
            VarArg::Value(brush) => {
                publish(&self.registry, self.id, brush);
                return;
            }
            VarArg::State(source) => (source.clone(), None),
            VarArg::StateVal(derived) => (derived.as_state().clone(), Some(derived)),
        };
        let registry = self.registry.clone();
        let id = self.id;
        let watched = source.clone();
        let active = Rc::new(Cell::new(true));
        let filter = active.clone();
        let watch = source.watch(move || {
            if filter.get() {
                publish(&registry, id, watched.get_ref().clone());
            }
        });
        self.bindings.on_retire(move || {
            active.set(false);
            drop((watch, derived));
        });
        publish(&self.registry, id, source.get_ref().clone());
    }
}

#[derive(Clone, Copy)]
struct CellBackgrounds {
    id: ElementId,
    owners: [Option<ElementId>; 2],
}

#[derive(Clone, Copy, PartialEq)]
struct Area {
    owner: ElementId,
    clip: Rect,
    anchor: Rect,
}

#[derive(Clone, PartialEq)]
struct Paint {
    brush: Brush,
    clip: Rect,
    anchor: Rect,
}

pub(super) struct Layer {
    canvas: ElementId,
    revision: Option<PreparedRevision>,
    rows: Vec<ElementId>,
    cells: Vec<CellBackgrounds>,
    areas: State<Rc<[Area]>>,
    scratch: Vec<Area>,
}

impl Layer {
    pub fn install(
        ctx: &mut BuildContext,
        canvas: &mut CanvasView,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = ctx.window_shared(Registry::default).upgrade().unwrap();
        let brushes = registry.0.clone();
        let areas = State::<Rc<[Area]>>::new(Rc::from([]));
        let geometry = areas.clone();
        let paints = Derived::computed_eq([areas.dependency(), brushes.dependency()], move || {
            let brushes = brushes.get_ref();
            let mut images = Vec::new();
            let mut fills = Vec::new();
            for area in &**geometry.get_ref() {
                if let Some(brush) = brushes.get(&area.owner) {
                    if matches!(brush, Brush::Image(_)) && !images.contains(brush) {
                        images.push(brush.clone());
                    }
                    fills.push(Paint {
                        brush: brush.clone(),
                        clip: area.clip,
                        anchor: area.anchor,
                    });
                }
            }
            (fills, images)
        });
        let result = paints.clone();
        let scene = Derived::computed([paints.dependency()], move || {
            let (fills, images) = result.as_state().get_ref().clone();
            CanvasScene::new(move |canvas, metrics| {
                for fill in &fills {
                    fill.draw(canvas, f64::from(metrics.scale_factor))?;
                }
                Ok(())
            })
            .with_image_brushes(images)
        });
        canvas
            .position(absolute())
            .inset_top(px(0.0))
            .inset_left(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .scene(scene.clone())
            .exclude_from_semantics()
            .paint_layer(i32::MIN)
            .positioned_paint(false)
            .set_pointer_events(PointerEvents::None);
        on_native_retire(ctx, canvas, move || {
            scene.clear_bindings();
            paints.clear_bindings();
        })?;
        Ok(Self {
            canvas: canvas.id(),
            revision: None,
            rows: vec![],
            cells: vec![],
            areas,
            scratch: vec![],
        })
    }

    pub fn update(
        &mut self,
        tree: &LayoutTree,
        root: ElementId,
        table: &context::Part,
    ) -> gfx_ui::errors::Result<()> {
        let reading = table.reading();
        let revision = reading.prepared_revision();
        if self.revision != revision {
            self.rows.clear();
            self.cells.clear();
            if table.facts().get_val().has_column_declarations {
                collect_cells(tree, root, &reading, &mut self.rows, &mut self.cells)?;
            }
            self.revision = revision;
        }
        self.scratch.clear();
        if !self.cells.is_empty() {
            let canvas = tree.node(self.canvas)?.location_in_parent();
            let table = tree.node(root)?.location_in_parent();
            let origin = (f64::from(canvas.x - table.x), f64::from(canvas.y - table.y));
            let row_area = self
                .rows
                .iter()
                .filter_map(|&id| bounds(tree, id, root, origin))
                .reduce(|left, right| left.union(right));
            if let Some(row_area) = row_area {
                let mut anchors = HashMap::new();
                for cell in &self.cells {
                    let Some(clip) = bounds(tree, cell.id, root, origin) else {
                        continue;
                    };
                    if clip.is_zero_area() {
                        continue;
                    }
                    for owner in cell.owners.into_iter().flatten() {
                        let anchor = anchors.entry(owner).or_insert_with(|| {
                            reading.prepared_part(owner)?.facts.column_paint_span.map(
                                |[left, right]| {
                                    Rect::new(
                                        f64::from(left) - origin.0,
                                        row_area.y0,
                                        f64::from(right) - origin.0,
                                        row_area.y1,
                                    )
                                },
                            )
                        });
                        if let Some(anchor) = anchor {
                            self.scratch.push(Area {
                                owner,
                                clip,
                                anchor: *anchor,
                            });
                        }
                    }
                }
            }
        }
        if **self.areas.get_ref() != self.scratch {
            self.areas.set(Rc::from(self.scratch.as_slice()));
        }
        Ok(())
    }
}

fn collect_cells(
    tree: &LayoutTree,
    root: ElementId,
    reading: &Reading<context::Family>,
    rows: &mut Vec<ElementId>,
    cells: &mut Vec<CellBackgrounds>,
) -> anyhow::Result<()> {
    for id in tree.node(root)?.child_ids() {
        if let Some(part) = reading.prepared_part(id) {
            if !part.facts.in_table || matches!(part.kind, Kind::Table | Kind::Caption) {
                continue;
            }
            if part.kind.cell() {
                if !part.facts.fully_collapsed && part.facts.column_paint_owners != [None; 2] {
                    cells.push(CellBackgrounds {
                        id,
                        owners: part.facts.column_paint_owners,
                    });
                }
                continue;
            }
            if matches!(
                part.kind,
                Kind::Header | Kind::Body | Kind::Footer | Kind::Row
            ) {
                rows.push(id);
            }
        }
        collect_cells(tree, id, reading, rows, cells)?;
    }
    Ok(())
}

fn bounds(tree: &LayoutTree, id: ElementId, root: ElementId, origin: (f64, f64)) -> Option<Rect> {
    let part = tree.node(id).ok()?;
    let (width, height) = part.size();
    let (mut x, mut y) = (-origin.0, -origin.1);
    for node in part.ancestors() {
        if node.id() == root {
            return Some(Rect::new(x, y, x + f64::from(width), y + f64::from(height)));
        }
        if !node.is_visible() {
            return None;
        }
        let location = node.location_in_parent();
        x += f64::from(location.x);
        y += f64::from(location.y);
    }
    None
}

impl Paint {
    fn draw(&self, canvas: &mut Canvas, scale: f64) -> gfx_ui::errors::Result<()> {
        let brush = |anchor: Rect| {
            to_tileink_brush(
                &self.brush,
                anchor.x0 as f32,
                anchor.y0 as f32,
                anchor.width() as f32,
                anchor.height() as f32,
            )
        };
        if matches!(self.brush, Brush::Solid(_)) {
            canvas.push_rect(self.clip, Radius::ZERO, brush(self.clip)?);
            return Ok(());
        }
        // Image tiles are positioned and sized from the originating declaration, including
        // when the cell spans later columns. Snap their size so the repeat is bounded by
        // presentation pixels even if an authored track is much narrower than one pixel.
        let snap = |x: f64| (x * scale).round() / scale;
        let left = snap(self.anchor.x0);
        let width = snap(self.anchor.x1) - left;
        if width <= 0.0 || self.anchor.height() <= 0.0 {
            return Ok(());
        }
        let mut offset = left + ((self.clip.x0 - left) / width).floor() * width;
        while offset < self.clip.x1 {
            let end = offset + width;
            if end <= offset {
                break;
            }
            let area = Rect::new(
                offset.max(self.clip.x0),
                self.clip.y0,
                end.min(self.clip.x1),
                self.clip.y1,
            );
            let anchor = Rect::new(offset, self.anchor.y0, end, self.anchor.y1);
            canvas.push_rect(area, Radius::ZERO, brush(anchor)?);
            offset = end;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{
        testing::with_build_context,
        utils::gradient::{ColorStop, GradientStops},
    };

    #[test]
    fn column_paint_rebinding_retires_the_previous_source_without_layout_changes() {
        with_build_context(|ctx| {
            let mut column = super::super::TableColumn::build(ctx).unwrap();
            let theme = crate::theme::Theme::default();
            column.configure(ctx, &theme).unwrap();
            let registry = ctx.window_shared(Registry::default).upgrade().unwrap();
            let id = column.id();
            let revision = ctx.tree.structure_generation();
            let first = State::new(Brush::Solid(Color {
                r: 40,
                g: 50,
                b: 60,
                a: 255,
            }));
            column.set_column_background(ctx, &first).unwrap();
            assert_eq!(registry.0.get_ref().get(&id), Some(&*first.get_ref()));
            let second = State::new(Brush::Solid(Color {
                r: 70,
                g: 20,
                b: 60,
                a: 255,
            }));
            column.set_column_background(ctx, &second).unwrap();
            first.set(Color::TRANSPARENT.into());
            assert_eq!(registry.0.get_ref().get(&id), Some(&*second.get_ref()));
            assert_eq!(ctx.tree.structure_generation(), revision);
            column.drop_widget(ctx).unwrap();
            assert!(!registry.0.get_ref().contains_key(&id));
            second.set(Brush::Solid(Color {
                r: 90,
                g: 20,
                b: 60,
                a: 255,
            }));
            assert!(!registry.0.get_ref().contains_key(&id));
        });
    }

    #[test]
    fn a_spanning_cell_repeats_its_originating_image_and_skips_a_zero_width_tile() {
        let brush = Brush::Linear {
            stops: GradientStops {
                stops: vec![
                    ColorStop {
                        position: 0.0,
                        color: Color {
                            r: 40,
                            g: 50,
                            b: 60,
                            a: 255,
                        },
                    },
                    ColorStop {
                        position: 1.0,
                        color: Color {
                            r: 70,
                            g: 20,
                            b: 60,
                            a: 255,
                        },
                    },
                ],
            },
            p0: [0., 0.],
            p1: [1., 0.],
        };
        let mut canvas = Canvas::new(100, 80, 1.0);
        let mut paint = Paint {
            brush,
            clip: Rect::new(0., 12., 45., 40.),
            anchor: Rect::new(25., 0., 45., 80.),
        };
        paint.draw(&mut canvas, 1.0).unwrap();
        assert_eq!(
            canvas.draw_count(),
            3,
            "RTL may repeat to the left of the originating column"
        );
        paint.anchor.x1 = paint.anchor.x0 + 0.1;
        paint.draw(&mut canvas, 1.0).unwrap();
        assert_eq!(canvas.draw_count(), 3);
    }
}
