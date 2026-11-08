//! Physical moves own the preview; framework Drag only supplies capture and its cursor policy.
use super::*;
use gfx_ui::{
    input::MouseButton,
    interaction::{PointerButtonChange, PointerButtonObserver, PointerObserver},
};
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub inverse: Affine,
    pub size: (f32, f32),
    pub half: (f64, f64),
}
pub(super) struct Pointer {
    pub context: RefCell<Option<ColorPickerContext>>,
    pub geometry: Cell<Option<Geometry>>,
    pub axis: StateCell<Axis>,
    alive: Cell<bool>,
    pressed: Cell<bool>,
    epoch: Cell<u64>,
    offset: Cell<(f64, f64)>,
    position: Cell<Option<(f32, f32)>>,
    observer: RefCell<Option<PointerObserver>>,
    buttons: RefCell<Option<PointerButtonObserver>>,
}
#[cfg(test)]
mod tests;
struct Lease(Rc<Pointer>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl Pointer {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> gfx_ui::errors::Result<Rc<Self>> {
        let pointer = Rc::new(Self {
            context: RefCell::default(),
            geometry: Cell::new(None),
            axis: StateCell::new(Axis::Saturation),
            alive: Cell::new(true),
            pressed: Cell::new(false),
            epoch: Cell::new(0),
            offset: Cell::new((0., 0.)),
            position: Cell::new(None),
            observer: RefCell::default(),
            buttons: RefCell::default(),
        });
        let lease = Lease(pointer.clone());
        ctx.on_unmount(owner, move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(pointer)
    }
    pub fn stop(&self) {
        self.pressed.set(false);
        if let Some(observer) = self.observer.borrow().as_ref() {
            observer.set_enabled(false);
        }
    }
    fn retire(&self) {
        self.alive.set(false);
        self.stop();
        self.context.take();
        self.observer.take();
        self.buttons.take();
    }
    fn model(&self) -> Option<super::super::model::Model> {
        self.alive
            .get()
            .then(|| self.context.borrow().as_ref()?.model().ok())
            .flatten()
    }
    fn point(&self, position: (f32, f32)) -> anyhow::Result<Option<(f64, f64)>> {
        anyhow::ensure!(
            position.0.is_finite() && position.1.is_finite(),
            "Color pointer position must be finite"
        );
        let Some(geometry) = self.geometry.get() else {
            return Ok(None);
        };
        let point = geometry.inverse * Point::new(f64::from(position.0), f64::from(position.1));
        let offset = self.offset.get();
        Ok(Some((
            ((point.x - offset.0) / f64::from(geometry.size.0)).clamp(0., 1.),
            (1. - (point.y - offset.1) / f64::from(geometry.size.1)).clamp(0., 1.),
        )))
    }
    pub fn install(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        root: &mut Rect,
        targets: [ElementId; 2],
    ) -> gfx_ui::errors::Result<()> {
        self.stop();
        if self.observer.borrow().is_none() {
            let weak = Rc::downgrade(self);
            let observer = ctx.pointer_observer(root.id(), move |event| {
                if let Some(pointer) = weak.upgrade()
                    && pointer.pressed.get()
                {
                    let Some(model) = pointer.model() else {
                        pointer.stop();
                        return Ok(());
                    };
                    let state = model.snapshot()?;
                    if model.reset_version() != pointer.epoch.get()
                        || !state.active
                        || state.disabled
                        || !event.buttons.contains(&MouseButton::Left)
                    {
                        pointer.stop();
                        return Ok(());
                    }
                    if pointer.position.replace(Some(event.position)) != Some(event.position)
                        && let Some((s, v)) = pointer.point(event.position)?
                    {
                        model.context().set_saturation_value(s, v)?;
                    }
                }
                Ok(())
            })?;
            observer.set_enabled(false);
            self.observer.replace(Some(observer));
        }
        if self.buttons.borrow().is_none() {
            let weak = Rc::downgrade(self);
            let observer = ctx.pointer_button_observer(root.id(), move |event| {
                if let Some(pointer) = weak.upgrade() {
                    match event.change {
                        PointerButtonChange::Released {
                            button: MouseButton::Left,
                            ..
                        }
                        | PointerButtonChange::Cancelled { button: None }
                        | PointerButtonChange::Cancelled {
                            button: Some(MouseButton::Left),
                        } => pointer.stop(),
                        _ => (),
                    }
                }
                Ok(())
            })?;
            observer.set_enabled(true);
            self.buttons.replace(Some(observer));
        }
        let pointer = self.clone();
        root.on_mouse_down(ctx, MouseButton::Left, move |event| {
            if event.pointer().buttons != [MouseButton::Left] {
                return Ok(());
            }
            let Some(model) = pointer.model() else {
                return Ok(());
            };
            let state = model.snapshot()?;
            if !state.active || state.disabled {
                return Ok(());
            }
            let Some(geometry) = pointer.geometry.get() else {
                return Ok(());
            };
            let local = geometry.inverse * Point::new(event.event.x.into(), event.event.y.into());
            let center = (
                state.saturation * f64::from(geometry.size.0),
                (1. - state.brightness) * f64::from(geometry.size.1),
            );
            pointer.offset.set(
                if (local.x - center.0).abs() <= geometry.half.0
                    && (local.y - center.1).abs() <= geometry.half.1
                {
                    (local.x - center.0, local.y - center.1)
                } else {
                    (0., 0.)
                },
            );
            let epoch = model.reset_version();
            let position = (event.event.x, event.event.y);
            if let Some((s, v)) = pointer.point(position)? {
                model.context().set_saturation_value(s, v)?;
            }
            let state = model.snapshot()?;
            if epoch != model.reset_version() || !state.active || state.disabled {
                return Ok(());
            }
            pointer.epoch.set(epoch);
            pointer.position.set(Some(position));
            pointer.pressed.set(true);
            if let Some(observer) = pointer.observer.borrow().as_ref() {
                observer.set_enabled(true);
            }
            event.request_focus_with_visibility(targets[pointer.axis.get_val().index()], false);
            Ok(())
        });
        // Register capture without a second value update: even sub-threshold physical moves
        // already flow through the observer, exactly once per real coordinate.
        root.on_drag(ctx, |_| Ok(()));
        Ok(())
    }
}
