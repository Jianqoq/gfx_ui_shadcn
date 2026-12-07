//! Horizontal table input and presentation share the native scrollbar controller.
mod chrome;
use super::{
    TableScrollbarMode,
    parts::{Surface, TableGridSurface},
};
use crate::{
    bindings::Bindings,
    layout_direction::LayoutDirection,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Color,
    build::{BuildContext, SceneInfo, Widget},
    elements::{DynChildren, ScrollBarX, ScrollControllerX},
    ids::ElementId,
    interaction::component_event::HorizontalScrollDirection,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    motion::{AnimationHandle, Ease, tween},
    prelude::flex_column,
    props::RectOutlineLayer,
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    var::{StateCell, VarCellArg},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

const STEP: f32 = 40.0;

pub(super) struct Scroll {
    controller: ScrollControllerX,
    viewport: ElementId,
    rtl: Cell<bool>,
    writing_controller: Cell<bool>,
    overflow: StateCell<bool>,
    mode: StateCell<TableScrollbarMode>,
    mode_bindings: Bindings,
    translation: StateCell<Affine>,
    focus_visible: StateCell<bool>,
    frame: RefCell<PresentationFrame>,
    keyboard: RefCell<Option<(f32, AnimationHandle)>>,
}
impl Scroll {
    fn new(controller: ScrollControllerX, viewport: ElementId) -> Self {
        Self {
            controller,
            viewport,
            rtl: Cell::new(false),
            writing_controller: Cell::new(false),
            overflow: StateCell::new(false),
            mode: StateCell::new(TableScrollbarMode::default()),
            mode_bindings: Bindings::default(),
            translation: StateCell::new(Affine::IDENTITY),
            focus_visible: StateCell::new(false),
            frame: RefCell::new(PresentationFrame::default()),
            keyboard: RefCell::new(None),
        }
    }

    pub fn install(
        ctx: &mut BuildContext,
        surface: &mut TableGridSurface,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let owner = surface.id();
        let viewport = surface.viewport.id();
        let scroll = Rc::new(Self::new(surface.scrollbar.controller(), viewport));
        scroll.mode_bindings.attach(ctx, owner)?;
        chrome::install(ctx, surface, &scroll)?;
        let content = surface.content().id();
        let plane = &mut surface.grid;
        let plane_id = plane.id();
        // The backdrop, column paint and cells share one clip and scroll transform.
        plane
            .width(gfx_ui::lib::taffy::Dimension::max_content())
            .flex_direction(flex_column());
        plane.surface_mut().translate(&scroll.translation);

        let root = &mut surface.root;
        let offset = Rc::downgrade(&scroll);
        let watch = scroll.controller.watch_logical_offset(move |_| {
            if let Some(scroll) = offset.upgrade()
                && !scroll.writing_controller.get()
            {
                scroll.stop_keyboard();
                scroll.update_translation();
            }
        });
        ctx.on_unmount(owner, move |_| {
            drop(watch);
            Ok(())
        })?;
        let state = scroll.clone();
        root.on_scroll_by(ctx, move |e| {
            let delta = e.remaining_delta().0;
            if delta == 0.0 {
                return Ok(());
            }
            let moved = state.move_by(-delta)?;
            e.consume_delta(-moved, 0.0);
            Ok(())
        });
        let state = scroll.clone();
        root.on_wheel(ctx, move |e| {
            if e.event.modifiers.control_key() {
                return Ok(());
            }
            let (x, y) = e.remaining_delta();
            let shifted = x == 0.0 && e.event.modifiers.shift_key();
            let delta = if shifted { y } else { x };
            if delta == 0.0 {
                return Ok(());
            }
            let consumed = -state.move_by(-delta * STEP)? / STEP;
            if shifted {
                e.consume_delta(0.0, consumed);
            } else {
                e.consume_delta(consumed, 0.0);
            }
            Ok(())
        });
        root.clip_children(true);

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
        ctx.on_horizontal_scroll_key(owner, move |e| {
            if !state.overflows() {
                return Ok(false);
            }
            let step = match e.event.direction {
                HorizontalScrollDirection::Left => -STEP,
                HorizontalScrollDirection::Right => STEP,
            };
            state.key_step(&mut e.build_context()?, owner, step)
        })?;
        let state = scroll.clone();
        ctx.observe_descendant_focus(owner, move |e| {
            let target = e.event.id;
            if !state.overflows() || !e.is_layout_descendant(target, content) {
                return Ok(());
            }
            let Some(bounds) = state.frame.borrow().border_bounds_in(target, plane_id) else {
                return Ok(());
            };
            let layout = e.taffy_layout(viewport)?;
            let origin = e.taffy_layout(plane_id)?.location.x - layout.border.left;
            let width = layout.size.width - layout.border.left - layout.border.right;
            if state.reveal_focus(bounds.x0 as f32 + origin, bounds.x1 as f32 + origin, width)? {
                e.request_redraw();
            }
            Ok(())
        })?;
        Ok(scroll)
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
        }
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
        if ctx.tree.node(viewport)?.is_visible()
            && ctx.tree.layout(surface.content().id())?.size.width
                > ctx.tree.layout(self.viewport)?.size.width
        {
            return ctx.capture_presentation(viewport, &mut self.frame.borrow_mut(), |ctx| {
                surface.after_compute_layout(ctx)
            });
        }
        surface.after_compute_layout(ctx)
    }

    pub fn update_tab_stop(&self, root: &DynChildren, ctx: &SceneCtx) {
        let viewport = root.id();
        let fallback = self.overflows() && !ctx.has_sequential_focus_descendant(self.viewport);
        let interaction = root.interaction_handle();
        interaction.set_tab_stop(fallback);
        // A resize can remove the fallback Tab stop while it still owns focus.
        interaction.set_focus_target(fallback || ctx.focused_element() == Some(viewport));
    }

    pub fn metrics(
        &self,
        bar: &mut ScrollBarX,
        viewport: f32,
        content: f32,
        direction: LayoutDirection,
    ) -> anyhow::Result<()> {
        let rtl = direction == LayoutDirection::Rtl;
        if self.controller.viewport_extent() == viewport
            && self.controller.content_extent() == content
            && self.rtl.get() == rtl
        {
            return Ok(());
        }
        let offset = self.offset();
        let old_range = self.controller.max_offset();
        if rtl != self.rtl.get() || old_range != (content - viewport).max(0.0) {
            self.stop_keyboard();
        }
        self.write_controller(|| {
            // The platform scrollport pages by seven eighths of its visible extent.
            bar.page_step(Some((viewport * 0.875).floor()));
            bar.set_metrics(
                (viewport, 0.0),
                (content, 0.0),
                Some((viewport, chrome::GUTTER)),
            )?;
            self.rtl.set(rtl);
            self.overflow
                .set_if_changed(self.controller.max_offset() > 0.0);
            self.controller.set_offset(offset + self.origin())?;
            Ok(())
        })
    }

    fn overflows(&self) -> bool {
        self.overflow.get_val()
    }

    fn origin(&self) -> f32 {
        if self.rtl.get() {
            self.controller.max_offset()
        } else {
            0.0
        }
    }

    fn offset(&self) -> f32 {
        self.controller.logical_offset() - self.origin()
    }

    fn move_by(&self, delta: f32) -> anyhow::Result<f32> {
        anyhow::ensure!(delta.is_finite(), "Table scroll delta must be finite");
        self.stop_keyboard();
        self.write_controller(|| self.controller.scroll_by(delta))
    }

    fn reveal_focus(&self, start: f32, end: f32, viewport: f32) -> anyhow::Result<bool> {
        let offset = self.offset();
        if start >= end || viewport <= 0.0 || (end > offset && start < offset + viewport) {
            return Ok(false);
        }
        self.stop_keyboard();
        let centered = (f64::from(start) + f64::from(end) - f64::from(viewport)) * 0.5;
        self.publish(centered as f32)?;
        Ok(self.offset() != offset)
    }

    fn key_step(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
        delta: f32,
    ) -> anyhow::Result<bool> {
        let current = self.offset();
        let requested = self
            .keyboard
            .borrow()
            .as_ref()
            .map_or(current, |(target, _)| *target);
        let origin = self.origin();
        let target = (requested + delta + origin).clamp(0.0, self.controller.max_offset()) - origin;
        if target == requested {
            // The source has ordinary scroll chaining. An exhausted Table hands
            // the arrow to its next horizontal scroll ancestor.
            return Ok(false);
        }
        self.controller.cancel_pointer_press();

        // Chromium uses a constant 150 ms ease-in-out for a keyboard scroll. Each
        // repeated arrow adds to the destination and resumes from the sampled position.
        let transition = tween(150.0).easing(Ease::CubicBezier(0.42, 0.0, 0.58, 1.0));
        let generator = transition.generator(f64::from(current), f64::from(target), 0.0)?;
        let sample = Rc::downgrade(self);
        let finished = sample.clone();
        let animation = ctx.motion(owner)?.register(
            generator,
            transition,
            move |value, _| {
                if let Some(scroll) = sample.upgrade() {
                    // The generator interpolates two finite positions in the measured range.
                    scroll
                        .publish(value.value as f32)
                        .expect("keyboard tween positions are finite");
                }
                Ok(())
            },
            Some(Box::new(move || {
                if let Some(scroll) = finished.upgrade() {
                    scroll.stop_keyboard();
                }
            })),
        )?;
        self.stop_keyboard();
        self.keyboard.replace(Some((target, animation)));
        Ok(true)
    }

    fn stop_keyboard(&self) {
        let running = self.keyboard.borrow_mut().take();
        if let Some((_, animation)) = running {
            animation.retire();
        }
    }

    fn publish(&self, next: f32) -> anyhow::Result<()> {
        self.write_controller(|| {
            self.controller.set_offset(next + self.origin())?;
            Ok(())
        })
    }

    fn write_controller<T>(&self, write: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
        self.writing_controller.set(true);
        let result = write();
        self.writing_controller.set(false);
        self.update_translation();
        result
    }

    fn update_translation(&self) {
        self.translation
            .set_if_changed(Affine::translate((-f64::from(self.offset()), 0.0)));
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn with_model(run: impl FnOnce(&Rc<Scroll>, &mut ScrollBarX, &mut BuildContext)) {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut bar = ScrollBarX::build(ctx).unwrap();
            let scroll = Rc::new(Scroll::new(bar.controller(), bar.id()));
            run(&scroll, &mut bar, ctx);
        });
    }

    #[test]
    fn overflow_clamps_consumption_and_restores_zero_when_content_fits() {
        with_model(|s, bar, _| {
            s.metrics(bar, 100.0, 250.0, LayoutDirection::Ltr).unwrap();
            assert_eq!(s.move_by(80.0).unwrap(), 80.0);
            assert_eq!(s.move_by(100.0).unwrap(), 70.0);
            assert_eq!(s.move_by(1.0).unwrap(), 0.0);
            assert!(s.move_by(f32::NAN).is_err());
            assert_eq!(s.offset(), 150.0);
            s.metrics(bar, 300.0, 250.0, LayoutDirection::Ltr).unwrap();
            assert_eq!(s.offset(), 0.0);
        });
    }

    #[test]
    fn rtl_scroll_keeps_physical_consumption_and_reclamps_on_direction_change() {
        with_model(|scroll, bar, _| {
            scroll
                .metrics(bar, 100.0, 250.0, LayoutDirection::Rtl)
                .unwrap();
            assert_eq!(bar.controller().logical_offset(), 150.0);
            assert_eq!(scroll.move_by(80.0).unwrap(), 0.0);
            assert_eq!(scroll.move_by(-80.0).unwrap(), -80.0);
            assert_eq!(bar.controller().logical_offset(), 70.0);
            assert_eq!(scroll.translation.get_val(), Affine::translate((80.0, 0.0)));
            assert_eq!(scroll.move_by(-100.0).unwrap(), -70.0);
            assert_eq!(scroll.move_by(-1.0).unwrap(), 0.0);
            assert!(scroll.move_by(f32::INFINITY).is_err());
            scroll
                .metrics(bar, 200.0, 250.0, LayoutDirection::Rtl)
                .unwrap();
            assert_eq!(scroll.offset(), -50.0);
            scroll
                .metrics(bar, 200.0, 250.0, LayoutDirection::Ltr)
                .unwrap();
            assert_eq!(scroll.translation.get_val(), Affine::IDENTITY);
            assert_eq!(scroll.move_by(10.0).unwrap(), 10.0);
        });
    }

    #[test]
    fn wholly_hidden_focus_centers_while_existing_visible_ink_keeps_its_offset() {
        with_model(|scroll, bar, _| {
            scroll
                .metrics(bar, 180.0, 800.0, LayoutDirection::Ltr)
                .unwrap();
            assert!(scroll.reveal_focus(390.0, 450.0, 180.0).unwrap());
            assert_eq!(scroll.offset(), 330.0);
            scroll.move_by(100.0).unwrap();
            assert!(!scroll.reveal_focus(390.0, 450.0, 180.0).unwrap());
            assert_eq!(scroll.offset(), 430.0);
            assert!(scroll.reveal_focus(740.0, 790.0, 180.0).unwrap());
            assert_eq!(scroll.offset(), 620.0);
            scroll
                .metrics(bar, 180.0, 800.0, LayoutDirection::Rtl)
                .unwrap();
            assert!(scroll.reveal_focus(-270.0, -210.0, 180.0).unwrap());
            assert_eq!(scroll.offset(), -330.0);
        });
    }

    #[test]
    fn repeated_arrows_accumulate_the_pending_destination_and_chain_at_the_edge() {
        with_model(|scroll, bar, ctx| {
            let owner = bar.id();
            scroll
                .metrics(bar, 180.0, 250.0, LayoutDirection::Ltr)
                .unwrap();
            assert!(scroll.key_step(ctx, owner, STEP).unwrap());
            assert_eq!(scroll.keyboard.borrow().as_ref().unwrap().0, 40.0);
            assert!(scroll.key_step(ctx, owner, STEP).unwrap());
            assert_eq!(scroll.keyboard.borrow().as_ref().unwrap().0, 70.0);
            assert!(!scroll.key_step(ctx, owner, STEP).unwrap());
            assert_eq!(scroll.keyboard.borrow().as_ref().unwrap().0, 70.0);
            scroll.move_by(10.0).unwrap();
            assert!(scroll.keyboard.borrow().is_none());
            assert_eq!(scroll.offset(), 10.0);
        });
    }
}
