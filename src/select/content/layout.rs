//! Selected alignment tracks its logical direction; ordinary positioning tracks the anchor.
use super::{SelectContentProps, Surface, paint};
mod geometry;
mod rows;
use crate::select::{
    SelectPopupSurface, SelectScrollButtonSurface,
    model::{Model, has_layout},
    position::{AlignedInput, aligned},
    scroll::Scroll,
};
use crate::{
    anchored::{Align, Placement, PositionOffsets, Side},
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    layout_direction::{LayoutDirection, paragraph_direction},
    scoped,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::Rect,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Dimension},
    scene::scene_ctx::SceneCtx,
    text::{TextStyle, TextStyleOverlay},
    var::{State, StateCell},
};
use std::rc::Rc;
const MIN_POPUP_WIDTH: f64 = 144.;
pub(super) struct Layout {
    pub props: SelectContentProps,
    pub matrix: StateCell<Affine>,
    // A missing anchored side means the selected item is aligned with the trigger.
    pub source_position: StateCell<(Option<Side>, Align)>,
    pub offsets: State<PositionOffsets>,
    geometry: Option<(geometry::Inputs, geometry::Geometry)>,
    direction: DirectionReading,
    css_direction: scoped::Provider<Option<LayoutDirection>>,
    viewport: StateCell<(f32, f32)>,
    width: StateCell<Dimension>,
    height: StateCell<Dimension>,
    bindings: Bindings,
    _paragraph: TextStyleOverlay,
    was_open: bool,
    placed: bool,
    placement: Option<Placement>,
    pub(super) rows_dirty: bool,
    row_width: f32,
}
impl Layout {
    pub fn new(
        ctx: &mut BuildContext,
        root: &mut Rect,
        popup: &mut Rect,
        scroll: &Scroll,
    ) -> anyhow::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        let direction = use_direction(ctx, root)?;
        // The default portal has a distinct physical CSS scope. Base UI context still
        // comes from the logical ancestors of the Select.
        let css_direction = scoped::Provider::<Option<LayoutDirection>>::inherited(ctx, popup)?;
        let paragraph = ctx.text_style_overlay(popup)?;
        let authored = css_direction.value();
        paragraph.set(
            ctx,
            bindings.value([authored.dependency()], move || TextStyle {
                direction: authored.get_val().map(paragraph_direction),
                ..Default::default()
            }),
        )?;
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
        let offsets = State::new(PositionOffsets::default());
        let redraw = Rc::downgrade(&root.get_base().get_redraw_signal());
        let watch = offsets.watch(move || {
            if let Some(redraw) = redraw.upgrade() {
                redraw.set(true);
            }
        });
        bindings.on_retire(move || drop(watch));
        Ok(Self {
            props: SelectContentProps::default(),
            matrix: StateCell::new(Affine::IDENTITY),
            source_position: scroll.0.source_position.clone(),
            offsets,
            geometry: None,
            direction,
            css_direction,
            viewport,
            width: StateCell::new(Dimension::length(MIN_POPUP_WIDTH as f32)),
            height,
            bindings,
            _paragraph: paragraph,
            was_open: false,
            placed: false,
            placement: None,
            rows_dirty: true,
            row_width: 0.,
        })
    }
    pub fn bind<
        W: Widget + StyleExt + 'static,
        U: SelectScrollButtonSurface,
        D: SelectScrollButtonSurface,
        P: SelectPopupSurface,
    >(
        &self,
        surface: &mut Surface<W, U, D, P>,
    ) {
        let authored = self.css_direction.value();
        let flow = self.bindings.cell([authored.dependency()], move || {
            authored.get_val().unwrap_or_default()
        });
        surface
            .popup
            .width(&self.width)
            .height(&self.height)
            .layout_direction(&flow);
        surface.list.layout_direction(&flow);
        surface.scroller.layout_direction(&flow);
        surface.body.layout_direction(&flow);
    }
    pub fn configure(
        &mut self,
        props: SelectContentProps,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.source_position
            .set_if_changed((Some(props.position.side), props.position.align));
        let direction = self.css_direction.value();
        if let Some(authored) = &props.layout_direction {
            bindings.watch(authored, move |value| direction.set_if_changed(Some(value)));
        } else {
            direction.set_if_changed(None);
        }
        self.props = props;
        self.geometry = None;
        self.placed = false;
        Ok(())
    }
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.direction.prepare(ctx)?;
        self.css_direction.prepare(ctx)?;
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
        U: SelectScrollButtonSurface,
        D: SelectScrollButtonSurface,
        P: SelectPopupSurface,
    >(
        &mut self,
        ctx: &mut SceneCtx,
        s: &mut Surface<W, U, D, P>,
        model: &Model<T>,
        scroll: &Scroll,
        progress: f32,
    ) -> anyhow::Result<Option<Side>> {
        let direction = self.direction.source().get_val();
        let requested = self.props.position;
        let source_position = |placement: Placement| {
            (
                Some(placement.rendered_side(requested.side, direction)),
                placement.align,
            )
        };
        if !model.view().open.get_val() {
            if progress == 0. {
                // The browser Positioner starts without the previous opening's anchor width.
                self.width
                    .set_if_changed(Dimension::length(MIN_POPUP_WIDTH as f32));
            }
            // The exit keeps its accepted paint, even if callbacks or anchor geometry change.
            if let Some(p) = self.placement {
                self.project(ctx, s.popup.as_ref(), p, progress, false)?;
            }
            if progress == 0.
                && self.source_position.get_val().0.is_none()
                && let Some((_, anchored)) = self.geometry
            {
                self.source_position
                    .set_if_changed(source_position(anchored.placement));
            }
            return Ok(None);
        }
        if !model.value_is_measured() {
            return Ok(None);
        }
        let Some(anchor) = model.anchor() else {
            return Ok(None);
        };
        let width = anchor
            .device_size(ctx.scale_factor())
            .0
            .max(MIN_POPUP_WIDTH);
        self.width.set_if_changed(Dimension::length(width as f32));
        let content = f64::from(s.body.get_base().get_size().1);
        let actual_width = f64::from(s.popup.get_base().get_size().0);
        // Zero-height content is a valid completed empty Popup, including its focus lifecycle.
        if (actual_width - width).abs() > 0.03 {
            return Ok(None);
        }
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
        let inputs = geometry::Inputs {
            anchor,
            viewport,
            width,
            content_height: content,
            authored_max_height: f64::from(self.props.max_height),
            position: requested,
            direction,
            flow: if self.css_direction.value().get_val() == Some(LayoutDirection::Rtl) {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            offset_revision: self.offsets.revision(),
        };
        let first_open = !self.was_open;
        let direction_changed = self
            .geometry
            .is_some_and(|(previous, _)| previous.direction != direction);
        let anchored = if !first_open
            && let Some((key, cached)) = self.geometry
            && key == inputs
        {
            cached
        } else {
            // Application callbacks may be reentrant. Release the State borrow before calling them.
            let offsets = self.offsets.get_ref().clone();
            let anchored = inputs.resolve((!offsets.is_empty()).then_some(&offsets))?;
            self.geometry = Some((inputs, anchored));
            anchored
        };
        let max_height = anchored.max_height;
        scroll.0.max_height.set(max_height);
        let align_item = self.props.align_item_with_trigger && !model.opened_by_touch();
        if first_open {
            self.was_open = true;
            self.placed = false;
            scroll.0.aligned.set(None);
            if align_item
                && (model.value_geometry().is_none()
                    || model
                        .alignment_node()
                        .and_then(|node| node.text())
                        .is_none())
            {
                // Match Base's first Positioner pass before sampling newly mounted text. Keep
                // the popup unexposed until the next layout, when an absent label can still
                // complete through the ordinary trigger-edge fallback.
                scroll.metrics(content, anchored.height);
                self.project(ctx, s.popup.as_ref(), anchored.placement, progress, true)?;
                ctx.request_redraw();
                return Ok(None);
            }
        }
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
                // A row-count change by itself retains the selected-text alignment.
                placement.release_height(content, max_height)?;
                scroll.0.auto_height.set(true);
                scroll.0.aligned.set(Some(placement));
            }
            self.rows_dirty = false;
            self.row_width = row_width;
        }
        let previous_alignment = (self.placed && direction_changed)
            .then(|| scroll.0.aligned.get())
            .flatten();
        if !self.placed || previous_alignment.is_some() {
            scroll.0.auto_height.set(false);
            let aligned = if align_item {
                let (origin, offset) = if let Some(previous) = previous_alignment {
                    ((previous.x, previous.y), scroll.0.offset.get_val())
                } else {
                    (
                        geometry::popup_layout_origin(ctx.tree, s.popup.as_ref())?,
                        0.,
                    )
                };
                let text = model
                    .alignment_node()
                    .and_then(|node| node.text())
                    .and_then(|(label, painted)| {
                        geometry::alignment_text(
                            ctx.tree,
                            s.body.as_ref(),
                            label,
                            painted,
                            origin,
                            offset,
                        )
                    });
                aligned(AlignedInput {
                    trigger: anchor,
                    value: model.value_geometry(),
                    text,
                    viewport,
                    width,
                    natural_height: content,
                    max_height,
                    direction,
                    previous: previous_alignment,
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
        let positioned = source_position(anchored.placement);
        let (placement, height) = if let Some(p) = scroll.0.aligned.get() {
            self.source_position
                .set_if_changed((None, anchored.placement.align));
            (
                Placement {
                    x: p.x,
                    y: p.y,
                    side: Side::Bottom,
                    origin: (width / 2., content / 2.),
                    ..anchored.placement
                },
                p.height.min(max_height),
            )
        } else {
            self.source_position.set_if_changed(positioned);
            (anchored.placement, anchored.height)
        };
        scroll.metrics(content, height);
        let initial_entry = model.finish_initial_layout(ctx.tree, scroll.0.aligned.get().is_some());
        // Native focus does not run the browser's implicit scrollIntoView. Initial
        // selection and keyboard-visible focus request it explicitly; pointer hover
        // and an unchanged focus during wheel/arrow scrolling must not pull it back.
        let reveal = model.take_reveal().or_else(|| {
            if initial_entry {
                model.entry_target()
            } else {
                None
            }
        });
        if let Some(id) = reveal
            && has_layout(ctx.tree, id)
        {
            scroll.reveal(id)?;
        }
        self.placement = Some(placement);
        self.project(ctx, s.popup.as_ref(), placement, progress, true)?;
        Ok(positioned.0)
    }
    fn project(
        &self,
        ctx: &SceneCtx,
        popup: &impl Widget,
        placement: Placement,
        progress: f32,
        entering: bool,
    ) -> anyhow::Result<()> {
        self.matrix.set_if_changed(paint::matrix(paint::Paint {
            placement,
            owner: geometry::popup_layout_origin(ctx.tree, popup)?,
            scale: f64::from(ctx.scale_factor()),
            progress,
            align_item: self.props.align_item_with_trigger,
            entering,
        }));
        Ok(())
    }
}
