//! Horizontal table overflow consumes only its actual movement and keeps vertical continuation.
use super::parts::Surface;
use crate::{
    bindings::Bindings,
    layout_direction::LayoutDirection,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Color,
    build::{BuildContext, SceneInfo, Widget},
    elements::DynChildren,
    ids::ElementId,
    interaction::component_event::HorizontalScrollDirection,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    motion::{AnimationHandle, Ease, tween},
    prelude::flex_column,
    props::RectOutlineLayer,
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc};

const STEP: f32 = 40.0;

#[derive(Default)]
pub(super) struct Scroll {
    offset: StateCell<f32>,
    limits: StateCell<(f32, f32)>,
    translation: StateCell<Affine>,
    focus_visible: StateCell<bool>,
    frame: RefCell<PresentationFrame>,
    keyboard: RefCell<Option<(f32, AnimationHandle)>>,
}
impl Scroll {
    pub fn install(
        ctx: &mut BuildContext,
        surface: &mut impl Surface,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let scroll = Rc::new(Self::default());
        let viewport = surface.id();
        let content = surface.content().id();
        let plane = surface.scroll_plane_mut();
        let plane_id = plane.id();
        // The backdrop, column paint and cells share one clip and scroll transform.
        plane
            .width(gfx_ui::lib::taffy::Dimension::max_content())
            .flex_direction(flex_column());
        plane.surface_mut().translate(&scroll.translation);

        let root = surface.parts_mut().0;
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
        ctx.observe_focused(viewport, move |e| {
            focus_in.set_if_changed(e.event.focus_visible);
            Ok(())
        })?;
        let focus_out = scroll.focus_visible.clone();
        ctx.observe_blurred(viewport, move |_| {
            focus_out.set_if_changed(false);
            Ok(())
        })?;
        let state = scroll.clone();
        ctx.on_horizontal_scroll_key(viewport, move |e| {
            if !state.overflows() {
                return Ok(false);
            }
            let step = match e.event.direction {
                HorizontalScrollDirection::Left => -STEP,
                HorizontalScrollDirection::Right => STEP,
            };
            state.key_step(&mut e.build_context()?, viewport, step)
        })?;
        let state = scroll.clone();
        ctx.observe_descendant_focus(viewport, move |e| {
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
            if state.reveal_focus(bounds.x0 as f32 + origin, bounds.x1 as f32 + origin, width) {
                e.request_redraw();
            }
            Ok(())
        })?;
        Ok(scroll)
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
                > ctx.tree.layout(viewport)?.size.width
        {
            return ctx.capture_presentation(viewport, &mut self.frame.borrow_mut(), |ctx| {
                surface.after_compute_layout(ctx)
            });
        }
        surface.after_compute_layout(ctx)
    }

    pub fn update_tab_stop(&self, root: &DynChildren, ctx: &SceneCtx) {
        let viewport = root.id();
        let fallback = self.overflows() && !ctx.has_sequential_focus_descendant(viewport);
        let interaction = root.interaction_handle();
        interaction.set_tab_stop(fallback);
        // A resize can remove the fallback Tab stop while it still owns focus.
        interaction.set_focus_target(fallback || ctx.focused_element() == Some(viewport));
    }

    pub fn metrics(&self, viewport: f32, content: f32, direction: LayoutDirection) {
        let range = (content - viewport).max(0.0);
        let (min, max) = match direction {
            LayoutDirection::Ltr => (0.0, range),
            LayoutDirection::Rtl => (-range, 0.0),
        };
        if self.limits.get_val() != (min, max) {
            self.stop_keyboard();
            self.limits.set_if_changed((min, max));
        }
        self.publish(self.offset.get_val().clamp(min, max));
    }

    fn overflows(&self) -> bool {
        let (min, max) = self.limits.get_val();
        max > min
    }

    fn move_by(&self, delta: f32) -> anyhow::Result<f32> {
        anyhow::ensure!(delta.is_finite(), "Table scroll delta must be finite");
        self.stop_keyboard();
        let old = self.offset.get_val();
        let (min, max) = self.limits.get_val();
        let next = (f64::from(old) + f64::from(delta)).clamp(f64::from(min), f64::from(max)) as f32;
        self.publish(next);
        Ok(next - old)
    }

    fn reveal_focus(&self, start: f32, end: f32, viewport: f32) -> bool {
        let offset = self.offset.get_val();
        if start >= end || viewport <= 0.0 || (end > offset && start < offset + viewport) {
            return false;
        }
        let (min, max) = self.limits.get_val();
        let centered = (f64::from(start) + f64::from(end) - f64::from(viewport)) * 0.5;
        let next = centered.clamp(f64::from(min), f64::from(max)) as f32;
        self.stop_keyboard();
        self.publish(next);
        next != offset
    }

    fn key_step(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
        delta: f32,
    ) -> anyhow::Result<bool> {
        let current = self.offset.get_val();
        let requested = self
            .keyboard
            .borrow()
            .as_ref()
            .map_or(current, |(target, _)| *target);
        let (min, max) = self.limits.get_val();
        let target = (requested + delta).clamp(min, max);
        if target == requested {
            // The source has ordinary scroll chaining. An exhausted Table hands
            // the arrow to its next horizontal scroll ancestor.
            return Ok(false);
        }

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
                    scroll.publish(value.value as f32);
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

    fn publish(&self, next: f32) {
        self.offset.set_if_changed(next);
        self.translation
            .set_if_changed(Affine::translate((-f64::from(next), 0.0)));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_clamps_consumption_and_restores_zero_when_content_fits() {
        let s = Scroll::default();
        s.metrics(100.0, 250.0, LayoutDirection::Ltr);
        assert_eq!(s.move_by(80.0).unwrap(), 80.0);
        assert_eq!(s.move_by(100.0).unwrap(), 70.0);
        assert_eq!(s.move_by(1.0).unwrap(), 0.0);
        assert!(s.move_by(f32::NAN).is_err());
        assert_eq!(s.offset.get_val(), 150.0);
        s.metrics(300.0, 250.0, LayoutDirection::Ltr);
        assert_eq!(s.offset.get_val(), 0.0);
    }

    #[test]
    fn rtl_scroll_keeps_physical_consumption_and_reclamps_on_direction_change() {
        let scroll = Scroll::default();
        scroll.metrics(100.0, 250.0, LayoutDirection::Rtl);
        assert_eq!(scroll.move_by(80.0).unwrap(), 0.0);
        assert_eq!(scroll.move_by(-80.0).unwrap(), -80.0);
        assert_eq!(scroll.translation.get_val(), Affine::translate((80.0, 0.0)));
        assert_eq!(scroll.move_by(-100.0).unwrap(), -70.0);
        assert_eq!(scroll.move_by(-1.0).unwrap(), 0.0);
        assert!(scroll.move_by(f32::INFINITY).is_err());
        scroll.metrics(200.0, 250.0, LayoutDirection::Rtl);
        assert_eq!(scroll.offset.get_val(), -50.0);
        scroll.metrics(200.0, 250.0, LayoutDirection::Ltr);
        assert_eq!(scroll.translation.get_val(), Affine::IDENTITY);
        assert_eq!(scroll.move_by(10.0).unwrap(), 10.0);
    }

    #[test]
    fn wholly_hidden_focus_centers_while_existing_visible_ink_keeps_its_offset() {
        let scroll = Scroll::default();
        scroll.metrics(180.0, 800.0, LayoutDirection::Ltr);
        assert!(scroll.reveal_focus(390.0, 450.0, 180.0));
        assert_eq!(scroll.offset.get_val(), 330.0);
        scroll.move_by(100.0).unwrap();
        assert!(!scroll.reveal_focus(390.0, 450.0, 180.0));
        assert_eq!(scroll.offset.get_val(), 430.0);
        assert!(scroll.reveal_focus(740.0, 790.0, 180.0));
        assert_eq!(scroll.offset.get_val(), 620.0);
        scroll.metrics(180.0, 800.0, LayoutDirection::Rtl);
        assert!(scroll.reveal_focus(-270.0, -210.0, 180.0));
        assert_eq!(scroll.offset.get_val(), -330.0);
    }

    #[test]
    fn repeated_arrows_accumulate_the_pending_destination_and_chain_at_the_edge() {
        gfx_ui::testing::with_build_context(|ctx| {
            let viewport = gfx_ui::elements::Rect::build(ctx).unwrap();
            let owner = viewport.id();
            let scroll = Rc::new(Scroll::default());
            scroll.metrics(180.0, 250.0, LayoutDirection::Ltr);
            assert!(scroll.key_step(ctx, owner, STEP).unwrap());
            assert_eq!(scroll.keyboard.borrow().as_ref().unwrap().0, 40.0);
            assert!(scroll.key_step(ctx, owner, STEP).unwrap());
            assert_eq!(scroll.keyboard.borrow().as_ref().unwrap().0, 70.0);
            assert!(!scroll.key_step(ctx, owner, STEP).unwrap());
            assert_eq!(scroll.keyboard.borrow().as_ref().unwrap().0, 70.0);
            scroll.move_by(10.0).unwrap();
            assert!(scroll.keyboard.borrow().is_none());
            assert_eq!(scroll.offset.get_val(), 10.0);
        });
    }
}
