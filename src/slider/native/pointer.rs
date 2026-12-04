//! Actual window moves update the captured gesture before the framework drag threshold.
use super::*;
use gfx_ui::{
    ids::ElementId,
    input::MouseButton,
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerButtonObserver, PointerObserver,
        WindowPointer,
    },
    lib::peniko::kurbo::{Affine, Point},
};
use std::cell::Cell;
mod buttons;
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
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) enum HoverCapture {
    #[default]
    Free,
    Pressed(Option<usize>),
    Moved,
}
pub(super) struct Pointer {
    pub hover_capture: StateCell<HoverCapture>,
    parts: Rc<RefCell<Vec<Rc<thumb::Part>>>>,
    pub geometry: Cell<Geometry>,
    observer: RefCell<Option<PointerObserver>>,
    button_observer: RefCell<Option<PointerButtonObserver>>,
    visual_button: Cell<Option<MouseButton>>,
    hover_tracking: Cell<bool>,
    pub pending_clear_focus: Cell<bool>,
    redraw: Rc<Cell<bool>>,
    offset: Cell<f64>,
    last_position: Cell<Option<(f32, f32)>>,
    inset_radius: Cell<f64>,
    pub pending_focus: Cell<Option<ElementId>>,
}
impl Pointer {
    pub fn new(parts: Rc<RefCell<Vec<Rc<thumb::Part>>>>, redraw: Rc<Cell<bool>>) -> Rc<Self> {
        Rc::new(Self {
            parts,
            hover_capture: StateCell::new(HoverCapture::Free),
            geometry: Cell::default(),
            observer: RefCell::default(),
            button_observer: RefCell::default(),
            visual_button: Cell::new(None),
            hover_tracking: Cell::new(false),
            pending_clear_focus: Cell::new(false),
            redraw,
            offset: Cell::new(0.),
            last_position: Cell::new(None),
            inset_radius: Cell::new(0.),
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
                    // Re-sending the same automation/native coordinate is not physical motion.
                    // It must not activate capture hover or manufacture a value proposal.
                    if p.last_position.replace(Some(event.position)) == Some(event.position) {
                        return Ok(());
                    }
                    let model = weak.model()?;
                    if p.hover_capture.get_val() != HoverCapture::Free {
                        // Left mouse capture ends before the pointer's final button release.
                        // Subsequent Right-only moves still update the value, with ordinary hover.
                        p.hover_capture.set_if_changed(
                            if event.buttons.contains(&MouseButton::Left) {
                                HoverCapture::Moved
                            } else {
                                HoverCapture::Free
                            },
                        );
                    }
                    p.sync_hover(event);
                    if model.active_index().is_some() {
                        let before = model.active_index();
                        if let Some(value) = p.value_for(
                            &model.snapshot()?,
                            event.position,
                            model.control_direction(),
                        )? {
                            model.move_to(value)?;
                        }
                        if before != model.active_index() {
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
        if self.button_observer.borrow().is_none() {
            let pointer = Rc::downgrade(self);
            let weak = model.clone();
            let owner = control.id();
            let observer = ctx.pointer_button_observer(owner, move |event| {
                if let Some(pointer) = pointer.upgrade() {
                    pointer.button_event(&weak.model()?, owner, event)?;
                }
                Ok(())
            })?;
            observer.set_enabled(true);
            self.button_observer.replace(Some(observer));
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
        // Only a primary press focuses the hidden numeric input. Non-primary div presses
        // follow the browser default blur without proposing a new value.
        for button in [
            MouseButton::Right,
            MouseButton::Middle,
            MouseButton::Back,
            MouseButton::Forward,
        ] {
            root.on_mouse_down(ctx, button, |event| {
                event.request_clear_focus();
                Ok(())
            });
        }
        let pointer = self.clone();
        let weak = model.clone();
        root.on_mouse_down(ctx, MouseButton::Left, move |e| {
            // Native MouseDown fires per button; the source listens to first-button PointerDown.
            if e.pointer().buttons != [MouseButton::Left]
                || pointer.hover_capture.get_val() != HoverCapture::Free
            {
                return Ok(());
            }
            let model = weak.model()?;
            if let Some(target) = pointer.press(&model, (e.event.x, e.event.y), ordinal)? {
                pointer.pending_clear_focus.set(false);
                e.request_focus_with_visibility(target, false);
            }
            Ok(())
        });
        // Capture belongs to the framework; movement itself uses the observer, including moves
        // shorter than its intentional-drag threshold. There is only one proposal per real move.
        root.on_drag(ctx, |_| Ok(()));
    }
    pub(super) fn observe(&self, enabled: bool) {
        if let Some(o) = self.observer.borrow().as_ref() {
            o.set_enabled(
                enabled
                    || self.hover_tracking.get()
                    || self.hover_capture.get_val() != HoverCapture::Free,
            );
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
        // The source captures this radius at startPressing only when inset. Center presses
        // leave the previous reference intact; mode changes during capture do not reset it.
        if s.thumb_alignment.inset()
            && let Some(part) = self.parts.borrow().get(ordinal)
        {
            self.inset_radius.set(
                f64::from(if vertical {
                    part.size.get().1
                } else {
                    part.size.get().0
                }) * 0.5,
            );
        }
        self.offset.set(if direct.is_some() {
            self.parts
                .borrow()
                .get(ordinal)
                .map_or(0., |p| coordinate - axis_center(p))
        } else {
            0.
        });
        let value = self
            .value_for(&s, point, model.control_direction())?
            .unwrap_or(s.scale.min);
        if model.press(ordinal, direct.is_some(), value)? {
            self.last_position.set(Some(point));
            self.hover_capture
                .set_if_changed(HoverCapture::Pressed(direct));
            Ok(self.focus_target(model))
        } else {
            Ok(None)
        }
    }
    fn value_for(
        &self,
        s: &SliderSnapshot,
        point: (f32, f32),
        direction: Direction,
    ) -> anyhow::Result<Option<f64>> {
        let g = self.geometry.get();
        let local = g.inverse * Point::new(point.0.into(), point.1.into());
        let vertical = s.orientation == SliderOrientation::Vertical;
        let radius = self.inset_radius.get();
        let length = f64::from(if vertical { g.size.1 } else { g.size.0 });
        let travel = length - f64::from(g.start + g.end) - radius * 2.;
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
        Ok(Some(s.scale.pointer_value((distance - radius) / travel)?))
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
            let pointer = Pointer::new(
                Rc::new(RefCell::new(Vec::new())),
                root.get_base().get_redraw_signal(),
            );
            pointer
                .install(ctx, control.as_mut(), model.context())
                .unwrap();
            let original = pointer.observer.borrow().as_ref().unwrap().clone();
            let buttons = pointer.button_observer.borrow().as_ref().unwrap().clone();
            pointer
                .install(ctx, control.as_mut(), model.context())
                .unwrap();
            assert!(original.set_enabled(true));
            assert!(
                pointer.observer.borrow().as_ref().unwrap().is_enabled(),
                "reconfiguration allocated another retained observer"
            );
            original.set_enabled(false);
            assert!(buttons.set_enabled(false));
            assert!(
                !pointer
                    .button_observer
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .is_enabled(),
                "reconfiguration allocated another button observer"
            );
            buttons.set_enabled(true);
        });
    }
}
