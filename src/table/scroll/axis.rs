//! One native controller, one signed content position, and one keyboard target per axis.
use gfx_ui::{
    build::BuildContext,
    elements::{ScrollAxis, ScrollBar, ScrollController},
    ids::ElementId,
    motion::{AnimationHandle, Ease, tween},
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Clone, Copy)]
pub(super) enum KeyStep {
    Delta(f32),
    Start,
    End,
}

pub(super) struct Axis<D> {
    controller: ScrollController<D>,
    reversed: Cell<bool>,
    writing: Cell<bool>,
    position: StateCell<f32>,
    keyboard: RefCell<Option<(f32, AnimationHandle)>>,
}

impl<D: ScrollAxis> Axis<D> {
    pub fn new(controller: ScrollController<D>) -> Rc<Self> {
        Rc::new(Self {
            controller,
            reversed: Cell::new(false),
            writing: Cell::new(false),
            position: StateCell::new(0.0),
            keyboard: RefCell::new(None),
        })
    }

    pub fn bind(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let axis = Rc::downgrade(self);
        let watch = self.controller.watch_logical_offset(move |_| {
            if let Some(axis) = axis.upgrade()
                && !axis.writing.get()
            {
                axis.stop_keyboard();
                axis.sync_position();
            }
        });
        ctx.on_unmount(owner, move |_| {
            drop(watch);
            Ok(())
        })?;
        Ok(())
    }

    pub fn position(&self) -> StateCell<f32> {
        self.position.clone()
    }

    pub fn overflows(&self) -> bool {
        self.controller.max_offset() > 0.0
    }

    pub fn page_step(&self) -> f32 {
        page(self.controller.viewport_extent())
    }

    pub fn metrics(
        &self,
        bar: &mut ScrollBar<D>,
        viewport: (f32, f32),
        content: (f32, f32),
        rail: (f32, f32),
        reversed: bool,
    ) -> anyhow::Result<()> {
        let visible = D::viewport(viewport);
        let document = D::content(content);
        if self.controller.viewport_extent() == visible
            && self.controller.content_extent() == document
            && self.reversed.get() == reversed
        {
            return Ok(());
        }
        let offset = self.offset();
        let old_range = self.controller.max_offset();
        if reversed != self.reversed.get() || old_range != (document - visible).max(0.0) {
            self.stop_keyboard();
        }
        self.write(|| {
            bar.page_step(Some(page(visible)));
            bar.set_metrics(viewport, content, Some(rail))?;
            self.reversed.set(reversed);
            self.controller.set_offset(offset + self.origin())?;
            Ok(())
        })
    }

    fn origin(&self) -> f32 {
        if self.reversed.get() {
            self.controller.max_offset()
        } else {
            0.0
        }
    }

    fn offset(&self) -> f32 {
        self.controller.logical_offset() - self.origin()
    }

    pub fn move_by(&self, delta: f32) -> anyhow::Result<f32> {
        if delta == 0.0 {
            return Ok(0.0);
        }
        anyhow::ensure!(delta.is_finite(), "Table scroll delta must be finite");
        self.stop_keyboard();
        self.write(|| self.controller.scroll_by(delta))
    }

    pub fn reveal(&self, start: f32, end: f32, viewport: f32) -> anyhow::Result<bool> {
        let offset = self.offset();
        if start >= end || viewport <= 0.0 || (end > offset && start < offset + viewport) {
            return Ok(false);
        }
        self.stop_keyboard();
        let centered = (f64::from(start) + f64::from(end) - f64::from(viewport)) * 0.5;
        self.publish(centered as f32)?;
        Ok(self.offset() != offset)
    }

    pub fn key_step(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
        step: KeyStep,
    ) -> anyhow::Result<bool> {
        let current = self.offset();
        let requested = self
            .keyboard
            .borrow()
            .as_ref()
            .map_or(current, |(target, _)| *target);
        let origin = self.origin();
        let range = self.controller.max_offset();
        let position = match step {
            KeyStep::Delta(delta) => requested + delta + origin,
            KeyStep::Start => 0.0,
            KeyStep::End => range,
        };
        let target = position.clamp(0.0, range) - origin;
        if target == requested {
            return Ok(false);
        }
        self.controller.cancel_pointer_press();
        // Chromium runs a 150 ms ease-in-out for keyboard scrolling. Repeated
        // input adds to the destination and continues from the displayed sample.
        let transition = tween(150.0).easing(Ease::CubicBezier(0.42, 0.0, 0.58, 1.0));
        let generator = transition.generator(f64::from(current), f64::from(target), 0.0)?;
        let sample = Rc::downgrade(self);
        let finished = sample.clone();
        let animation = ctx.motion(owner)?.register(
            generator,
            transition,
            move |value, _| {
                if let Some(axis) = sample.upgrade() {
                    axis.publish(value.value as f32)
                        .expect("keyboard tween positions are finite");
                }
                Ok(())
            },
            Some(Box::new(move || {
                if let Some(axis) = finished.upgrade() {
                    axis.stop_keyboard();
                }
            })),
        )?;
        self.stop_keyboard();
        self.keyboard.replace(Some((target, animation)));
        Ok(true)
    }

    pub fn stop_keyboard(&self) {
        if let Some((_, animation)) = self.keyboard.borrow_mut().take() {
            animation.retire();
        }
    }

    fn publish(&self, next: f32) -> anyhow::Result<()> {
        self.write(|| {
            self.controller.set_offset(next + self.origin())?;
            Ok(())
        })
    }

    fn write<T>(&self, apply: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
        self.writing.set(true);
        let result = apply();
        self.writing.set(false);
        self.sync_position();
        result
    }

    fn sync_position(&self) {
        self.position.set_if_changed(self.offset());
    }
}

fn page(viewport: f32) -> f32 {
    (viewport * 0.875).floor()
}

#[cfg(test)]
mod tests;
