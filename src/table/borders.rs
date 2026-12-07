//! Collapsed table rules paint after the grid, above the backgrounds of both adjacent rows.
use super::context;
use crate::part_index::{PreparedPart, PreparedRevision, Reading};
use gfx_ui::{
    Color,
    build::Widget,
    elements::{CanvasScene, CanvasView},
    ids::ElementId,
    interaction::PointerEvents,
    layout::{LayoutTree, StyleExt},
    lib::{
        peniko::kurbo::{Affine, Rect},
        tileink::uniform_axis_scale,
    },
    prelude::*,
    rendering::backend::{PaintColor, Radius},
    scene::scene_ctx::SceneCtx,
    var::{Derived, State},
};
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Rule {
    part: ElementId,
    thickness: f32,
    top: bool,
    color: Color,
}

#[derive(Clone, Copy, PartialEq)]
struct PaintedRule {
    bounds: Rect,
    color: Color,
}

pub(super) struct Layer {
    canvas: ElementId,
    revision: Option<PreparedRevision>,
    rules: Vec<Rule>,
    rects: State<Rc<[PaintedRule]>>,
    scratch: Vec<PaintedRule>,
    _scene: Derived<CanvasScene>,
}

impl Layer {
    pub fn install(canvas: &mut CanvasView) -> Self {
        let rects = State::<Rc<[PaintedRule]>>::new(Rc::from([]));
        let source = rects.clone();
        let scene = Derived::computed([source.dependency()], move || {
            let rects = source.get_ref().clone();
            CanvasScene::new(move |canvas, _| {
                for rule in &*rects {
                    let color = rule.color;
                    let ink = PaintColor::from_rgba8(color.r, color.g, color.b, color.a);
                    canvas.push_rect(rule.bounds, Radius::ZERO, ink);
                }
                Ok(())
            })
        });
        canvas
            .position(absolute())
            .inset_top(px(0.0))
            .inset_left(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .scene(scene.clone())
            .exclude_from_semantics()
            .set_pointer_events(PointerEvents::None);
        Self {
            canvas: canvas.id(),
            revision: None,
            rules: Vec::new(),
            rects,
            scratch: Vec::new(),
            _scene: scene,
        }
    }

    pub fn update(
        &mut self,
        ctx: &SceneCtx,
        root: &impl Widget,
        part: &context::Part,
    ) -> gfx_ui::errors::Result<()> {
        let reading = part.reading();
        let revision = reading.prepared_revision();
        if self.revision != revision {
            self.rules.clear();
            collect_rules(ctx.tree, root.id(), &reading, &mut self.rules)?;
            self.revision = revision;
        }
        let origin = ctx.tree.node(self.canvas)?.location_in_parent();
        let origin = (f64::from(origin.x), f64::from(origin.y));
        let world = root.get_base().world_transform() * Affine::translate(origin);
        let grid = RuleGrid::new(world, ctx.scale_factor());
        self.scratch.clear();
        self.scratch.extend(self.rules.iter().filter_map(|rule| {
            Some(PaintedRule {
                bounds: rule.bounds(ctx.tree, root.id(), origin, grid)?,
                color: rule.color,
            })
        }));
        if **self.rects.get_ref() != self.scratch {
            self.rects.set(Rc::from(self.scratch.as_slice()));
        }
        Ok(())
    }
}

fn collect_rules(
    tree: &LayoutTree,
    root: ElementId,
    reading: &Reading<context::Family>,
    rules: &mut Vec<Rule>,
) -> anyhow::Result<()> {
    use context::Kind;
    for id in tree.node(root)?.child_ids() {
        if let Some(PreparedPart { kind, facts, scope }) = reading.prepared_part(id) {
            if matches!(kind, Kind::Table | Kind::Caption) || !facts.in_table {
                continue;
            }
            if facts.rule > 0.0
                && let Some(color) = scope.and_then(|scope| scope.rule_color)
            {
                rules.push(Rule {
                    part: id,
                    thickness: facts.rule,
                    top: kind == Kind::Footer,
                    color,
                });
            }
            if kind.cell() || (kind == Kind::Row && facts.height.is_none()) {
                continue;
            }
        }
        collect_rules(tree, id, reading, rules)?;
    }
    Ok(())
}

impl Rule {
    fn bounds(
        self,
        tree: &LayoutTree,
        root: ElementId,
        origin: (f64, f64),
        grid: Option<RuleGrid>,
    ) -> Option<Rect> {
        let part = tree.node(self.part).ok()?;
        let (width, height) = part.size();
        let mut x = -origin.0;
        let mut y = -origin.1;
        for node in part.ancestors() {
            if node.id() == root {
                let half = f64::from(self.thickness) * 0.5;
                let center = if self.top { y } else { y + f64::from(height) };
                let (top, bottom) = grid.map_or((center - half, center + half), |grid| {
                    (grid.align(center - half), grid.align(center + half))
                });
                return (width > 0.0 && bottom > top)
                    .then(|| Rect::new(x, top, x + f64::from(width), bottom));
            }
            if !node.is_visible() {
                return None;
            }
            let origin = node.location_in_parent();
            x += f64::from(origin.x);
            y += f64::from(origin.y);
        }
        None
    }
}

#[derive(Clone, Copy)]
struct RuleGrid {
    scale: f64,
    origin: f64,
}

impl RuleGrid {
    fn new(transform: Affine, dpi: f32) -> Option<Self> {
        uniform_axis_scale(transform)?;
        let [_, _, _, y_scale, _, y_origin] = transform.as_coeffs();
        Some(Self {
            scale: y_scale * f64::from(dpi),
            origin: y_origin * f64::from(dpi),
        })
    }

    fn align(self, y: f64) -> f64 {
        ((self.origin + y * self.scale).round() - self.origin) / self.scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_edges_use_the_presented_vertical_pixel_grid() {
        let base = Affine::translate((8.3, 4.4));
        let scrolled = Affine::translate((-80.0, 0.0)) * base;
        let grid = RuleGrid::new(base, 1.25).unwrap();
        let moved = RuleGrid::new(scrolled, 1.25).unwrap();
        for (logical, expected_pixel) in [(16.5, 26.0), (17.5, 27.0)] {
            let aligned = grid.align(logical);
            assert!(((aligned + 4.4) * 1.25 - expected_pixel).abs() < 1e-10);
            assert_eq!(aligned, moved.align(logical));
        }
        assert!(RuleGrid::new(Affine::rotate(0.1) * base, 1.25).is_none());
    }
}
