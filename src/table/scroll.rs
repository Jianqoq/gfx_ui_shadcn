//! Table scrollport input and presentation share the two native scrollbar controllers.
mod axis;
mod chrome;
mod viewport;

use super::{
    TableScrollbarMode,
    parts::{Surface, TableGridSurface},
};
use crate::{
    bindings::Bindings,
    theme::{Theme, alpha},
};
use axis::{Axis, KeyStep};
use gfx_ui::{
    Color,
    build::{BuildContext, SceneInfo, Widget},
    elements::{DynChildren, ScrollHorizontal, ScrollVertical},
    ids::ElementId,
    interaction::component_event::ScrollNavigation,
    layout::StyleExt,
    lib::{
        peniko::kurbo::{Affine, Vec2},
        taffy::Dimension,
    },
    prelude::flex_column,
    props::RectOutlineLayer,
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    var::{StateCell, VarCellArg},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
pub(super) use viewport::Sample;
use viewport::Viewport;

const STEP: f32 = 40.0;

pub(super) struct Scroll {
    x: Rc<Axis<ScrollHorizontal>>,
    y: Rc<Axis<ScrollVertical>>,
    viewport: ElementId,
    viewport_layout: Viewport,
    document_changed: Cell<bool>,
    mode: StateCell<TableScrollbarMode>,
    mode_bindings: Bindings,
    presentation_bindings: Bindings,
    focus_visible: StateCell<bool>,
    frame: RefCell<PresentationFrame>,
}
impl Scroll {
    pub fn install(
        ctx: &mut BuildContext,
        surface: &mut TableGridSurface,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let owner = surface.id();
        let viewport = surface.viewport.id();
        let scroll = Rc::new(Self {
            x: Axis::new(surface.scrollbar.controller()),
            y: Axis::new(surface.vertical_scrollbar.controller()),
            viewport,
            viewport_layout: Viewport::new(),
            document_changed: Cell::new(false),
            mode: StateCell::new(TableScrollbarMode::default()),
            mode_bindings: Bindings::default(),
            presentation_bindings: Bindings::default(),
            focus_visible: StateCell::new(false),
            frame: RefCell::new(PresentationFrame::default()),
        });
        scroll.mode_bindings.attach(ctx, owner)?;
        scroll.presentation_bindings.attach(ctx, owner)?;
        scroll.x.bind(ctx, owner)?;
        scroll.y.bind(ctx, owner)?;
        chrome::install(ctx, surface, &scroll)?;

        let content = surface.content().id();
        let plane = &mut surface.grid;
        let plane_id = plane.id();
        // The backdrop, column paint and cells share one clip and two-axis transform.
        plane
            .width(Dimension::max_content())
            .flex_direction(flex_column())
            .flex_shrink(0.0);
        let x = scroll.x.position();
        let y = scroll.y.position();
        let transform = scroll
            .presentation_bindings
            .cell([x.dependency(), y.dependency()], move || {
                Affine::translate((-f64::from(x.get_val()), -f64::from(y.get_val())))
            });
        plane.surface_mut().translate(&transform);

        let root = &mut surface.root;
        root.clip_children(true);
        let state = scroll.clone();
        root.on_scroll_by(ctx, move |e| {
            let (x, y) = e.remaining_delta();
            let (x, y) = state.consume(x, y, 1.0)?;
            e.consume_delta(x, y);
            Ok(())
        });
        let state = scroll.clone();
        root.on_wheel(ctx, move |e| {
            if e.event.modifiers.control_key() {
                return Ok(());
            }
            let (x, y) = e.remaining_delta();
            let movement = if x == 0.0 && e.event.modifiers.shift_key() {
                state.consume(y, 0.0, STEP)?
            } else {
                state.consume(x, y, STEP)?
            };
            // The nearest scrollport that can move owns this wheel tick. Passing
            // its clamped remainder out would move a second port on the same tick.
            if movement != (0.0, 0.0) {
                e.consume_delta(x, y);
            }
            Ok(())
        });
        let focus_in = scroll.focus_visible.clone();
        ctx.observe_focused(owner, move |e| {
            focus_in.set_if_changed(e.event.focus_visible);
            Ok(())
        })?;
        let focus_out = scroll.focus_visible.clone();
        ctx.observe_blurred(owner, move |_| {
            focus_out.set_if_changed(false);
            Ok(())
        })?;
        let state = scroll.clone();
        ctx.on_scroll_key(owner, move |e| {
            let key = e.event.navigation;
            state.key(&mut e.build_context()?, owner, key)
        })?;
        let state = scroll.clone();
        ctx.observe_descendant_focus(owner, move |e| {
            let target = e.event.id;
            if !state.overflows() || !e.is_layout_descendant(target, content) {
                return Ok(());
            }
            let frame = state.frame.borrow();
            let Some(bounds) = e.focus_reveal_bounds(&frame, plane_id) else {
                return Ok(());
            };
            let layout = e.taffy_layout(viewport)?;
            let origin = e.taffy_layout(plane_id)?.location;
            let x = origin.x - layout.border.left;
            let y = origin.y - layout.border.top;
            let width = layout.size.width - layout.border.left - layout.border.right;
            let height = layout.size.height - layout.border.top - layout.border.bottom;
            let moved_x = state
                .x
                .reveal(bounds.x0 as f32 + x, bounds.x1 as f32 + x, width)?;
            let moved_y = state
                .y
                .reveal(bounds.y0 as f32 + y, bounds.y1 as f32 + y, height)?;
            if moved_x != 0.0 || moved_y != 0.0 {
                e.project_focus_reveal(
                    &frame,
                    plane_id,
                    Vec2::new(-f64::from(moved_x), -f64::from(moved_y)),
                );
                e.request_redraw();
            }
            Ok(())
        })?;
        Ok(scroll)
    }

    fn consume(&self, x: f32, y: f32, sensitivity: f32) -> anyhow::Result<(f32, f32)> {
        let (x, y) = (-x * sensitivity, -y * sensitivity);
        anyhow::ensure!(
            x.is_finite() && y.is_finite(),
            "Table scroll deltas must be finite"
        );
        let x = self.x.move_by(x)?;
        let y = self.y.move_by(y)?;
        Ok((-x / sensitivity, -y / sensitivity))
    }

    fn key(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        key: ScrollNavigation,
    ) -> anyhow::Result<bool> {
        use ScrollNavigation::*;
        let step = match key {
            Left => return self.x.key_step(ctx, owner, KeyStep::Delta(-STEP)),
            Right => return self.x.key_step(ctx, owner, KeyStep::Delta(STEP)),
            Up => KeyStep::Delta(-STEP),
            Down => KeyStep::Delta(STEP),
            PageUp => KeyStep::Delta(-self.y.page_step()),
            PageDown => KeyStep::Delta(self.y.page_step()),
            Home => KeyStep::Start,
            End => KeyStep::End,
            _ => return Ok(false),
        };
        self.y.key_step(ctx, owner, step)
    }

    pub fn viewport(&self) -> ElementId {
        self.viewport
    }

    pub fn bind_mode(&self, mode: VarCellArg<'_, TableScrollbarMode>) {
        self.mode_bindings.clear();
        match mode {
            VarCellArg::Value(mode) => {
                self.mode.set_if_changed(mode);
            }
            VarCellArg::State(source) => {
                let target = self.mode.clone();
                self.mode_bindings.watch(source, move |mode| {
                    target.set_if_changed(mode);
                });
            }
        };
    }

    pub fn classic(&self) -> bool {
        self.mode.get_val() == TableScrollbarMode::Classic
    }

    pub fn note_layout_dirty(&self, dirty: bool) {
        self.viewport_layout.note_layout_dirty(dirty);
    }

    pub fn note_document_changed(&self, changed: bool) {
        self.document_changed.set(changed);
    }

    pub fn bind_outline(&self, root: &mut DynChildren, theme: &Theme, bindings: &Bindings) {
        let focus = self.focus_visible.clone();
        let palette = theme.tokens.clone();
        root.surface_mut().outlines(bindings.value(
            [focus.dependency(), palette.dependency()],
            move || {
                if focus.get_val() {
                    // The registry's universal outline-ring/50 also applies to the
                    // Chromium auto outline on this implicitly focusable viewport.
                    vec![
                        RectOutlineLayer::new(2.0, alpha(palette.get_val().ring, 0.5))
                            .minimum_radius(3.0),
                        RectOutlineLayer::new(2.0, Color::WHITE)
                            .offset(1.0)
                            .minimum_radius(3.0),
                    ]
                } else {
                    Vec::new()
                }
            },
        ));
    }

    pub fn scene(
        &self,
        surface: &mut impl Surface,
        ctx: &mut SceneCtx,
    ) -> gfx_ui::errors::Result<SceneInfo> {
        let viewport = surface.id();
        let client = ctx.tree.node(self.viewport)?.size();
        let content = ctx.tree.node(surface.content().id())?;
        if ctx.tree.node(viewport)?.is_visible()
            && (content.size().0 > client.0
                || content.size().1.max(content.content_size().1) > client.1)
        {
            return ctx.capture_presentation(viewport, &mut self.frame.borrow_mut(), |ctx| {
                surface.after_compute_layout(ctx)
            });
        }
        surface.after_compute_layout(ctx)
    }

    pub fn finish(
        &self,
        surface: &mut TableGridSurface,
        sample: Sample,
        stable_document: bool,
        ctx: &mut SceneCtx,
    ) -> gfx_ui::errors::Result<bool> {
        if !self
            .viewport_layout
            .resolve(sample, stable_document && !self.document_changed.get())
        {
            ctx.request_redraw();
            return Ok(false);
        }
        let old = (self.x.position().get_val(), self.y.position().get_val());
        self.x.metrics(
            &mut surface.scrollbar,
            sample.client,
            sample.document,
            (sample.client.0, chrome::GUTTER),
            sample.rtl,
        )?;
        self.y.metrics(
            &mut surface.vertical_scrollbar,
            sample.client,
            sample.document,
            (chrome::GUTTER, sample.client.1),
            false,
        )?;
        let root = surface.root.id();
        let fallback = self.overflows() && !ctx.has_sequential_focus_descendant(self.viewport);
        let interaction = surface.root.interaction_handle();
        interaction.set_tab_stop(fallback);
        // A resize can remove the fallback Tab stop while it still owns focus.
        interaction.set_focus_target(fallback || ctx.focused_element() == Some(root));
        Ok(old != (self.x.position().get_val(), self.y.position().get_val()))
    }

    fn overflows(&self) -> bool {
        self.x.overflows() || self.y.overflows()
    }
}
