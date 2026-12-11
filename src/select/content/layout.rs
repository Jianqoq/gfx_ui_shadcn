//! Initial selected alignment freezes its anchor; ordinary positioning continues tracking it.
use super::{SelectContentProps, Surface, paint};
mod rows;
use crate::select::{
    model::Model,
    position::{AlignedInput, aligned},
    scroll::Scroll,
};
use crate::{
    anchored::{
        Align, AnchorRect, ArrowGeometry, Collision, FlipTrace, Placement, ResolveInput, Side,
    },
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::Rect,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Dimension},
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
pub(super) struct Layout {
    pub props: SelectContentProps,
    pub matrix: StateCell<Affine>,
    // A missing anchored side means the selected item is aligned with the trigger.
    pub source_position: StateCell<(Option<Side>, Align)>,
    direction: DirectionReading,
    viewport: StateCell<(f32, f32)>,
    width: StateCell<Dimension>,
    height: StateCell<Dimension>,
    _bindings: Bindings,
    was_open: bool,
    placed: bool,
    placement: Option<Placement>,
    pub(super) rows_dirty: bool,
    row_width: f32,
}
impl Layout {
    pub fn new(ctx: &mut BuildContext, root: &mut Rect, scroll: &Scroll) -> anyhow::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        let direction = use_direction(ctx, root)?;
        let viewport = StateCell::new(ctx.viewport_size().unwrap_or((960., 720.)));
        let v = viewport.clone();
        root.on_mounted(ctx, move |e| {
            v.set_if_changed(e.window_size()?);
            Ok(())
        });
        let v = viewport.clone();
        root.on_viewport_resize_before_layout(ctx, move |e| {
            v.set_if_changed(e.window_size()?);
            Ok(())
        });
        let height = StateCell::new(Dimension::length(0.));
        let h = height.clone();
        bindings.watch(&scroll.0.height, move |v| {
            h.set_if_changed(Dimension::length(v as f32));
        });
        Ok(Self {
            props: SelectContentProps::default(),
            matrix: StateCell::new(Affine::IDENTITY),
            source_position: StateCell::new((Some(Side::Bottom), Align::Center)),
            direction,
            viewport,
            width: StateCell::new(Dimension::length(144.)),
            height,
            _bindings: bindings,
            was_open: false,
            placed: false,
            placement: None,
            rows_dirty: true,
            row_width: 0.,
        })
    }
    pub fn bind(&self, popup: &mut Rect) {
        popup.width(&self.width).height(&self.height);
    }
    pub fn configure(&mut self, props: SelectContentProps) -> anyhow::Result<()> {
        self.source_position
            .set_if_changed((Some(props.position.side), props.position.align));
        self.props = props;
        self.placed = false;
        Ok(())
    }
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.direction.prepare(ctx)?;
        if let Some(v) = ctx.viewport_size() {
            self.viewport.set_if_changed(v);
        }
        Ok(())
    }
    pub fn window_size(&self) -> &StateCell<(f32, f32)> {
        &self.viewport
    }
    pub fn closed(&mut self) {
        self.was_open = false;
        self.placed = false;
    }
    pub fn measure<
        T: Clone + PartialEq + 'static,
        W: Widget + StyleExt + WidgetTraceNode + 'static,
    >(
        &mut self,
        ctx: &mut SceneCtx,
        s: &mut Surface<W>,
        model: &Model<T>,
        scroll: &Scroll,
        progress: f32,
    ) -> anyhow::Result<bool> {
        if !model.value_is_measured() {
            return Ok(false);
        }
        let Some(anchor) = model.anchor() else {
            return Ok(false);
        };
        let width = anchor.device_size(ctx.scale_factor()).0.max(144.);
        self.width.set_if_changed(Dimension::length(width as f32));
        let content = f64::from(s.body.get_base().get_size().1);
        let actual_width = f64::from(s.popup.get_base().get_size().0);
        // Zero-height content is a valid completed empty Popup, including its focus lifecycle.
        if (actual_width - width).abs() > 0.03 {
            return Ok(false);
        }
        let open = model.view().open.get_val();
        let viewport = self
            .props
            .viewport
            .as_ref()
            .unwrap_or(&self.viewport)
            .get_val();
        anyhow::ensure!(
            [viewport.0, viewport.1]
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.),
            "invalid Select viewport"
        );
        let viewport = (f64::from(viewport.0), f64::from(viewport.1));
        scroll.0.viewport.set(viewport.1);
        let authored_max_height = f64::from(self.props.max_height);
        let natural = content.min(authored_max_height);
        let direction = self.direction.source().get_val();
        let requested = self.props.position;
        let source_position = |placement: Placement| {
            (
                Some(placement.rendered_side(requested.side, direction)),
                placement.align,
            )
        };
        let resolve = |height: f64, flip: &mut FlipTrace| {
            ResolveInput {
                anchor,
                inline: None,
                size: (width, height),
                viewport,
                position: requested,
                direction,
                flow: Direction::Ltr,
                arrow: ArrowGeometry {
                    size: (0., 0.),
                    client: (width.round(), height.round()),
                },
                collision: Collision::Dropdown,
                offsets: None,
                preferred_side: None,
            }
            .resolve_with_flip(flip)
        };
        let mut flip = FlipTrace::default();
        let initial = resolve(natural, &mut flip)?;
        // The collision box owns the size limit, including the preferred-side padding bias.
        let max_height = initial.available_height.min(authored_max_height);
        scroll.0.max_height.set(max_height);
        if !open {
            // Logical close retires input/AX immediately, but retained exit paint still needs
            // its accepted placement and CSS transform origin until opacity reaches zero.
            if let Some(p) = self.placement {
                self.project(ctx, s.popup.as_ref(), p, progress, false)?;
            }
            // The retained source Popup leaves selected-item alignment once it finishes closing.
            if progress == 0. && self.source_position.get_val().0.is_none() {
                self.source_position
                    .set_if_changed(source_position(initial.placement));
            }
            return Ok(false);
        }
        model.finish_initial_layout();
        let first_open = !self.was_open;
        if first_open {
            self.was_open = true;
            self.placed = false;
            scroll.0.aligned.set(None);
        }
        let body = s.body.get_base().world_bounds();
        let row_width = s.body.get_base().get_size().0;
        if self.rows_dirty || !self.placed || self.row_width != row_width {
            // Equal total height does not imply equal row geometry or membership. Capture
            // Taffy's dirty state before layout, then read intrinsic rows only after layout.
            let members = model.members();
            let mut measured = Vec::with_capacity(members.len());
            for node in members {
                if let Some(row) = rows::measure(ctx.tree, s.body.id(), node.id())? {
                    measured.push(row);
                }
            }
            let count_changed = self.placed && scroll.0.rows.borrow().len() != measured.len();
            scroll.0.rows.replace(measured);
            if count_changed && let Some(mut placement) = scroll.0.aligned.get() {
                // Base Positioner clears inline heights when its registered item count changes.
                // Preserve its anchored edge; reopening is the boundary for selected-text alignment.
                placement.release_height(content, max_height)?;
                scroll.0.auto_height.set(true);
                scroll.0.aligned.set(Some(placement));
            }
            self.rows_dirty = false;
            self.row_width = row_width;
        }
        if !self.placed {
            scroll.0.auto_height.set(false);
            let text = model
                .alignment_node()
                .and_then(|n| n.text())
                .map(|b| AnchorRect {
                    x: b.x - body.x0,
                    y: b.y - body.y0,
                    ..b
                });
            let aligned = if self.props.align_item_with_trigger && !model.opened_by_touch() {
                aligned(AlignedInput {
                    trigger: anchor,
                    value: model.value_geometry(),
                    text,
                    viewport,
                    width,
                    natural_height: content,
                    max_height,
                    direction,
                })?
            } else {
                None
            };
            scroll.0.aligned.set(aligned);
            if let Some(p) = aligned {
                scroll.metrics(content, p.height.min(max_height));
                scroll.publish(p.scroll);
            }
            self.placed = true;
        }
        let (placement, height) = if let Some(p) = scroll.0.aligned.get() {
            self.source_position
                .set_if_changed((None, initial.placement.align));
            (
                Placement {
                    x: p.x,
                    y: p.y,
                    side: Side::Bottom,
                    origin: (width / 2., content / 2.),
                    ..initial.placement
                },
                p.height.min(max_height),
            )
        } else {
            let height = natural.min(max_height);
            let p = if height < natural {
                // Floating UI's size reset continues the same flip pass after measuring the cap.
                resolve(height, &mut flip)?.placement
            } else {
                initial.placement
            };
            self.source_position.set_if_changed(source_position(p));
            (p, height)
        };
        scroll.metrics(content, height);
        // Native focus does not run the browser's implicit scrollIntoView. Initial
        // selection and keyboard-visible focus request it explicitly; pointer hover
        // and an unchanged focus during wheel/arrow scrolling must not pull it back.
        let reveal = model.take_reveal().or_else(|| {
            if first_open {
                model.entry_target()
            } else {
                None
            }
        });
        if let Some(id) = reveal {
            scroll.reveal(id)?;
        }
        self.placement = Some(placement);
        self.project(ctx, s.popup.as_ref(), placement, progress, true)?;
        Ok(true)
    }
    fn project(
        &self,
        ctx: &SceneCtx,
        popup: &Rect,
        placement: Placement,
        progress: f32,
        entering: bool,
    ) -> anyhow::Result<()> {
        let parent = popup.get_base().get_parent_pos();
        let local = ctx.tree.layout(popup.id())?.location;
        self.matrix.set_if_changed(paint::matrix(paint::Paint {
            placement,
            owner: (f64::from(parent.0 + local.x), f64::from(parent.1 + local.y)),
            scale: f64::from(ctx.scale_factor()),
            progress,
            align_item: self.props.align_item_with_trigger,
            entering,
        }));
        Ok(())
    }
}
