//! Actual window moves update the captured gesture before the framework drag threshold.
use super::*;
use gfx_ui::{
    ids::ElementId,
    input::MouseButton,
    interaction::PointerObserver,
    lib::peniko::kurbo::{Affine, Point},
};
use std::cell::Cell;
#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub size: (f32, f32),
    pub inverse: Affine,
    pub start: f32,
    pub end: f32,
}
impl Default for Geometry {
    fn default() -> Self {
        Self {
            size: (0., 0.),
            inverse: Affine::IDENTITY,
            start: 0.,
            end: 0.,
        }
    }
}
pub(super) struct Pointer {
    parts: Rc<RefCell<Vec<Rc<thumb::Part>>>>,
    pub geometry: Cell<Geometry>,
    observer: RefCell<Option<PointerObserver>>,
    offset: Cell<f64>,
    active: Cell<usize>,
    pub pending_focus: Cell<Option<ElementId>>,
}
impl Pointer {
    pub fn new(parts: Rc<RefCell<Vec<Rc<thumb::Part>>>>) -> Rc<Self> {
        Rc::new(Self {
            parts,
            geometry: Cell::default(),
            observer: RefCell::default(),
            offset: Cell::new(0.),
            active: Cell::new(0),
            pending_focus: Cell::new(None),
        })
    }
    pub fn install(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        control: &mut Rect,
        model: SliderContext,
    ) -> gfx_ui::errors::Result<()> {
        self.observe(false);
        // The control and model owner are stable for this widget's lifetime. Rebinding event
        // handlers must not retain another observer callback until window teardown.
        if self.observer.borrow().is_none() {
            let pointer = Rc::downgrade(self);
            let weak = model.clone();
            let observer = ctx.pointer_observer(control.id(), move |event| {
                if let Some(p) = pointer.upgrade() {
                    let model = weak.model()?;
                    if model.active_index().is_some() {
                        let before = model.active_index();
                        if let Some(value) = p.value_for(
                            &model.snapshot()?,
                            event.position,
                            p.active.get(),
                            model.direction(),
                        )? {
                            model.move_to(value)?;
                        }
                        if before != model.active_index() {
                            if let Some(i) = model.active_index() {
                                p.active.set(i);
                            }
                            p.pending_focus.set(p.focus_target(&model));
                        }
                    } else {
                        p.observe(false);
                    }
                }
                Ok(())
            })?;
            self.observer.replace(Some(observer));
        }
        self.install_target(ctx, control, model, None);
        Ok(())
    }
    pub fn install_target(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        root: &mut Rect,
        model: SliderContext,
        ordinal: Option<usize>,
    ) {
        let pointer = self.clone();
        let weak = model.clone();
        root.on_mouse_down(ctx, MouseButton::Left, move |e| {
            let model = weak.model()?;
            if let Some(target) = pointer.press(&model, (e.event.x, e.event.y), ordinal)? {
                e.request_focus_with_visibility(target, false);
            }
            Ok(())
        });
        let pointer = self.clone();
        root.on_mouse_up(ctx, MouseButton::Left, move |e| {
            pointer.observe(false);
            model.model()?.release(e.event.cancelled)
        });
        // Capture belongs to the framework; movement itself uses the observer, including moves
        // shorter than its intentional-drag threshold. There is only one proposal per real move.
        root.on_drag(ctx, |_| Ok(()));
    }
    pub(super) fn observe(&self, enabled: bool) {
        if let Some(o) = self.observer.borrow().as_ref() {
            o.set_enabled(enabled);
        }
    }
    fn focus_target(&self, model: &Model) -> Option<ElementId> {
        model
            .active_index()
            .and_then(|i| self.parts.borrow().get(i).and_then(|p| p.id.get()))
    }
    fn press(
        &self,
        model: &Model,
        point: (f32, f32),
        direct: Option<usize>,
    ) -> anyhow::Result<Option<ElementId>> {
        let s = model.snapshot()?;
        if s.disabled || s.values.is_empty() {
            return Ok(None);
        }
        let g = self.geometry.get();
        let local = g.inverse * Point::new(point.0.into(), point.1.into());
        let vertical = s.orientation == SliderOrientation::Vertical;
        let coordinate = if vertical { local.y } else { local.x };
        let axis_center = |p: &thumb::Part| {
            let pos = p.position.get_val();
            let size = p.size.get();
            f64::from(if vertical {
                pos.1 + size.1 * 0.5
            } else {
                pos.0 + size.0 * 0.5
            })
        };
        let ordinal = direct.or_else(|| {
            let parts = self.parts.borrow();
            let mut closest = None;
            let mut distance = f64::INFINITY;
            for p in parts.iter() {
                let d = (coordinate - axis_center(p)).abs();
                if d <= distance {
                    distance = d;
                    closest = Some(p.ordinal);
                }
            }
            closest
        });
        let Some(ordinal) = ordinal else {
            return Ok(None);
        };
        self.offset.set(if direct.is_some() {
            self.parts
                .borrow()
                .get(ordinal)
                .map_or(0., |p| coordinate - axis_center(p))
        } else {
            0.
        });
        let value = self
            .value_for(&s, point, ordinal, model.direction())?
            .unwrap_or(s.scale.min);
        if model.press(ordinal, direct.is_some(), value)? {
            if let Some(i) = model.active_index() {
                self.active.set(i);
            }
            Ok(self.focus_target(model))
        } else {
            Ok(None)
        }
    }
    fn value_for(
        &self,
        s: &SliderSnapshot,
        point: (f32, f32),
        ordinal: usize,
        direction: Direction,
    ) -> anyhow::Result<Option<f64>> {
        let g = self.geometry.get();
        let local = g.inverse * Point::new(point.0.into(), point.1.into());
        let vertical = s.orientation == SliderOrientation::Vertical;
        let extent = self.parts.borrow().get(ordinal).map_or(0., |p| {
            if vertical {
                p.size.get().1
            } else {
                p.size.get().0
            }
        });
        let length = f64::from(if vertical { g.size.1 } else { g.size.0 });
        let travel = length - f64::from(g.start + g.end + extent);
        if travel <= 0. {
            return Ok(None);
        }
        let coordinate = (if vertical { local.y } else { local.x }) - self.offset.get();
        let reverse = vertical || direction == Direction::Rtl;
        let distance = if reverse {
            length - coordinate
        } else {
            coordinate
        } - f64::from(if vertical { g.end } else { g.start });
        Ok(Some(s.scale.pointer_value(
            (distance - f64::from(extent) * 0.5) / travel,
        )?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconfiguration_reuses_the_owner_scoped_pointer_observer() {
        gfx_ui::testing::with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let mut control = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref(), StateCell::new(Direction::Ltr)).unwrap();
            model
                .configure(ctx, &SliderState::default(), SliderEvents::default())
                .unwrap();
            let pointer = Pointer::new(Rc::new(RefCell::new(Vec::new())));
            pointer
                .install(ctx, control.as_mut(), model.context())
                .unwrap();
            let original = pointer.observer.borrow().as_ref().unwrap().clone();
            pointer
                .install(ctx, control.as_mut(), model.context())
                .unwrap();
            assert!(original.set_enabled(true));
            assert!(
                pointer.observer.borrow().as_ref().unwrap().is_enabled(),
                "reconfiguration allocated another retained observer"
            );
            original.set_enabled(false);
        });
    }
}
