//! Native pointer transactions drive paint-only displacement and delegate settling to Motion.
mod touch;
use super::{
    DrawerChangeReason, DrawerContext,
    model::{Controller, Geometry},
    snap::{Release, Stops, dismiss_duration, dismiss_without_stop},
    stack::Member,
};
use crate::{bindings::Bindings, dialog::Presentation, motion, theme::Theme};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    input::MouseButton,
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerDevice, PointerObserver, TouchPhase,
        WindowTouch,
    },
    motion::{Ease, MotionPolicy},
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

const POPUP_EASE: Ease = Presentation::DRAWER_POPUP_EASE;
const OVERLAY_EASE: Ease = Presentation::DRAWER_OVERLAY_EASE;
#[derive(Default)]
struct Exclusions(RefCell<HashSet<ElementId>>);

pub(super) fn exclude(ctx: &mut BuildContext, owner: ElementId) -> gfx_ui::errors::Result<()> {
    let list = ctx.window_shared(Exclusions::default);
    let live = list.upgrade().expect("window owns Drawer swipe exclusions");
    if !live.0.borrow_mut().insert(owner) {
        return Ok(());
    }
    if let Err(error) = ctx.on_unmount(owner, move |_| {
        if let Some(list) = list.upgrade() {
            list.0.borrow_mut().remove(&owner);
        }
        Ok(())
    }) {
        live.0.borrow_mut().remove(&owner);
        return Err(error.into());
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Drag {
    input: DragInput,
    origin: (f32, f32),
    start: Instant,
    base: f32,
    delta: f32,
    offset: f32,
    last: Instant,
    velocity: f32,
    moved: bool,
    intended: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragInput {
    Pointer,
    Touch,
}

impl Drag {
    fn new(input: DragInput, origin: (f32, f32), base: f32, start: Instant) -> Self {
        Self {
            input,
            origin,
            start,
            base,
            delta: 0.0,
            offset: base,
            last: start,
            velocity: 0.0,
            moved: false,
            intended: false,
        }
    }
    fn record(&mut self, position: (f32, f32), geometry: Geometry, snaps: bool, now: Instant) {
        let (x, y) = (position.0 - self.origin.0, position.1 - self.origin.1);
        let main = geometry.direction.main((x, y));
        let cross = geometry.direction.main((y, x));
        let delta = main * geometry.direction.sign();
        self.moved |= main.abs() >= 1.0;
        if main.abs() >= cross.abs() && (delta > 0.0 || (delta < 0.0 && snaps)) {
            self.intended = true;
        }
        let offset = if snaps
            && geometry.direction == super::DrawerDirection::Down
            && self.base + delta < 0.0
        {
            -(-(self.base + delta)).sqrt()
        } else if !snaps && delta < 0.0 {
            self.base - (-delta).sqrt()
        } else {
            self.base + delta
        };
        let elapsed = millis(now.duration_since(self.last)).max(16.0);
        self.velocity = (offset - self.offset) / elapsed;
        self.last = now;
        self.offset = offset;
        self.delta = if snaps && geometry.direction == super::DrawerDirection::Down {
            delta
        } else {
            offset - self.base
        };
    }
    fn velocities(self, now: Instant) -> (f32, f32) {
        let overall = self.delta / millis(now.duration_since(self.start)).max(50.0);
        let recent = if now.duration_since(self.last) <= Duration::from_millis(80) {
            self.velocity
        } else {
            0.0
        };
        (overall, recent)
    }
}
fn millis(duration: Duration) -> f32 {
    duration.as_secs_f32() * 1000.0
}

pub(super) struct Motion {
    controller: Rc<Controller>,
    open: StateCell<bool>,
    policy: StateCell<MotionPolicy>,
    presentation: StateCell<Presentation>,
    pub measured: StateCell<(f32, f32)>,
    pub offset: StateCell<f32>,
    pub dimming: StateCell<f32>,
    pub dragging: StateCell<bool>,
    position_target: StateCell<(f32, MotionPolicy, Ease)>,
    dimming_target: StateCell<(f32, MotionPolicy, Ease)>,
    stops: RefCell<Stops>,
    drag: Cell<Option<Drag>>,
    touch: touch::Routing,
    moves: RefCell<Option<PointerObserver>>,
    stack: Rc<Member>,
}
impl Motion {
    pub fn new<P: Clone + 'static>(
        ctx: &mut BuildContext,
        scope: &Bindings,
        theme: &Theme,
        context: &DrawerContext<P>,
        mount: super::content::Mount,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let super::content::Mount {
            popup,
            viewport,
            stack,
            presentation,
        } = mount;
        let position_target = StateCell::new((0.0, MotionPolicy::Instant, POPUP_EASE));
        let dimming_target = StateCell::new((1.0, MotionPolicy::Instant, OVERLAY_EASE));
        let controller = context.controller()?;
        let motion = Rc::new(Self {
            open: controller.open.clone(),
            controller,
            policy: theme.motion.clone(),
            presentation,
            measured: StateCell::default(),
            offset: motion::bind_target(ctx, popup, scope, &position_target),
            dimming: motion::bind_target(ctx, popup, scope, &dimming_target),
            dragging: StateCell::new(false),
            position_target,
            dimming_target,
            stops: RefCell::default(),
            drag: Cell::new(None),
            touch: touch::Routing::new(ctx, popup),
            moves: RefCell::new(None),
            stack,
        });
        motion.stack.set_open(motion.open.get_val());

        let inputs = [
            motion.measured.dependency(),
            viewport.dependency(),
            motion.controller.points.dependency(),
            motion.controller.geometry.dependency(),
        ];
        let measured = motion.measured.clone();
        let points = motion.controller.points.clone();
        let geometry = motion.controller.geometry.clone();
        let stops = scope.value(inputs, move || {
            if geometry.get_val().direction.vertical() {
                Stops::new(
                    &points.get_ref(),
                    viewport.get_val().1,
                    measured.get_val().1,
                )
            } else {
                Stops::default()
            }
        });
        let weak = Rc::downgrade(&motion);
        let stop_source = stops.clone();
        let watch = stops.watch(move || {
            if let Some(motion) = weak.upgrade() {
                motion
                    .stops
                    .replace(stop_source.as_state().get_ref().clone());
                motion.cancel();
                motion.settle(true);
            }
        });
        scope.on_retire(move || drop(watch));
        motion.stops.replace(stops.as_state().get_ref().clone());

        let weak = Rc::downgrade(&motion);
        scope.watch(&motion.controller.active, move |_| {
            if let Some(motion) = weak.upgrade()
                && motion.drag.get().is_none()
            {
                motion.settle(false);
            }
        });
        let weak = Rc::downgrade(&motion);
        scope.watch(&motion.open, move |open| {
            if let Some(motion) = weak.upgrade() {
                batch(|| {
                    // Base UI releases the rear stack on logical close. The front portal
                    // stays mounted long enough to finish its own exit transition.
                    motion.stack.set_open(open);
                    motion.cancel();
                });
                if open {
                    motion
                        .presentation
                        .set_if_changed(Presentation::Drawer { exit_ms: 400 });
                    motion.settle(false);
                }
            }
        });
        let weak = Rc::downgrade(&motion);
        scope.watch(&motion.policy, move |policy| {
            if policy == MotionPolicy::Instant
                && let Some(motion) = weak.upgrade()
                && motion.drag.get().is_none()
            {
                motion.settle(true);
            }
        });
        let weak = Rc::downgrade(&motion);
        let direction = Cell::new(motion.controller.geometry.get_val().direction);
        scope.watch(&motion.controller.geometry, move |geometry| {
            if direction.replace(geometry.direction) != geometry.direction
                && let Some(motion) = weak.upgrade()
            {
                motion.cancel();
                motion.settle(true);
            }
        });
        motion.install(ctx, popup, scope, context.clone())?;
        Ok(motion)
    }

    pub fn measure(&self, (width, height): (f32, f32), stacked_height: bool) {
        // A stretched frame, including the reverse transition after logical close, is not
        // the rear drawer's own measurement. Feeding it back would move the transition target.
        let height = if stacked_height {
            self.measured.get_val().1
        } else {
            height
        };
        self.measured.set_if_changed((width, height));
        if self.drag.get().is_none() {
            self.stack.report(self.measured.get_val().1, 0.0, false);
        }
    }

    fn install<P: Clone + 'static>(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        popup: ElementId,
        scope: &Bindings,
        context: DrawerContext<P>,
    ) -> gfx_ui::errors::Result<()> {
        let list = ctx.window_shared(Exclusions::default);
        let weak = Rc::downgrade(self);
        let moves = ctx.pointer_observer(popup, move |event| {
            if let Some(motion) = weak.upgrade()
                && event.buttons.contains(&MouseButton::Left)
            {
                motion.movement(DragInput::Pointer, event.position, || {
                    event.suppress_primary_click();
                });
            }
            Ok(())
        })?;
        self.moves.replace(Some(moves.clone()));
        let weak = Rc::downgrade(self);
        let pointer_context = context.clone();
        let pointer_exclusions = list.clone();
        let buttons = ctx.pointer_button_observer(popup, move |event| {
            if let Some(motion) = weak.upgrade() {
                motion.button(event, popup, &pointer_context, &pointer_exclusions)?;
            }
            Ok(())
        })?;
        let weak = Rc::downgrade(self);
        let touches = ctx.touch_observer(popup, move |event| {
            if let Some(motion) = weak.upgrade() {
                motion.touch(event, popup, &context, &list)?;
            }
            Ok(())
        })?;
        buttons.set_enabled(true);
        touches.set_enabled(true);
        scope.on_retire(move || {
            moves.set_enabled(false);
            buttons.set_enabled(false);
            touches.set_enabled(false);
        });
        Ok(())
    }

    fn button<P: Clone + 'static>(
        &self,
        event: PointerButtonEvent<'_>,
        popup: ElementId,
        context: &DrawerContext<P>,
        list: &Weak<Exclusions>,
    ) -> anyhow::Result<()> {
        // Drawers use the raw contact lifetime. Touch-promoted mouse messages
        // cannot report a second finger or lost raw capture as a release.
        if event.device() == Some(PointerDevice::Touch) {
            return Ok(());
        }
        match event.change {
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                first: true,
            } => {
                self.start(
                    DragInput::Pointer,
                    event.pointer.position,
                    popup,
                    list,
                    |id| event.pointer.is_within(id),
                );
            }
            PointerButtonChange::Released { last: true, .. } => {
                self.release(DragInput::Pointer, context)?;
            }
            PointerButtonChange::Cancelled {
                button: None | Some(MouseButton::Left),
            } => self.interrupt(DragInput::Pointer),
            _ => {}
        }
        Ok(())
    }

    fn touch<P: Clone + 'static>(
        &self,
        event: WindowTouch<'_>,
        popup: ElementId,
        context: &DrawerContext<P>,
        list: &Weak<Exclusions>,
    ) -> anyhow::Result<()> {
        match event.phase {
            TouchPhase::Started => {
                if self.start(DragInput::Touch, event.position, popup, list, |id| {
                    event.origin_path().any(|origin| origin == id)
                }) {
                    self.touch
                        .start(event, self.controller.geometry.get_val().direction);
                }
            }
            TouchPhase::Moved
                if self
                    .drag
                    .get()
                    .is_some_and(|drag| drag.input == DragInput::Touch) =>
            {
                match self
                    .touch
                    .movement(event.position, self.controller.geometry.get_val().direction)
                {
                    touch::Decision::Wait => {}
                    touch::Decision::Scroll => self.interrupt(DragInput::Touch),
                    touch::Decision::Swipe => {
                        self.movement(DragInput::Touch, event.position, || {
                            event.contact().claim();
                        })
                    }
                }
            }
            TouchPhase::Moved => {}
            TouchPhase::Ended => self.release(DragInput::Touch, context)?,
            TouchPhase::Cancelled => self.interrupt(DragInput::Touch),
        }
        Ok(())
    }

    fn start(
        &self,
        input: DragInput,
        position: (f32, f32),
        popup: ElementId,
        list: &Weak<Exclusions>,
        within: impl Fn(ElementId) -> bool,
    ) -> bool {
        if self.drag.get().is_some()
            || !self.open.get_val()
            || self.stack.stack.get_val().count != 0
            || !within(popup)
            || list
                .upgrade()
                .is_some_and(|list| list.0.borrow().iter().copied().any(within))
        {
            return false;
        }
        self.drag.set(Some(Drag::new(
            input,
            position,
            self.offset.get_val(),
            Instant::now(),
        )));
        if input == DragInput::Pointer
            && let Some(moves) = self.moves.borrow().as_ref()
        {
            moves.set_enabled(true);
        }
        true
    }

    fn movement(&self, input: DragInput, position: (f32, f32), consume_click: impl FnOnce()) {
        let Some(mut drag) = self.drag.get().filter(|drag| drag.input == input) else {
            return;
        };
        if self.stack.stack.get_val().count != 0 {
            self.interrupt(input);
            return;
        }
        let geometry = self.controller.geometry.get_val();
        let (offset, progress) = {
            let stops = self.stops.borrow();
            let snaps = stops.available();
            drag.record(position, geometry, snaps, Instant::now());
            let progress = if snaps {
                stops.progress(drag.offset, drag.delta)
            } else {
                (drag.delta / geometry.direction.main(self.measured.get_val()).max(1.0))
                    .clamp(0.0, 1.0)
            };
            (drag.offset, progress)
        };
        self.drag.set(Some(drag));
        if drag.moved {
            consume_click();
            batch(|| {
                self.dragging.set_if_changed(true);
                self.position_target
                    .set_if_changed((offset, MotionPolicy::Instant, POPUP_EASE));
                self.dimming_target.set_if_changed((
                    self.overlay_alpha(progress),
                    MotionPolicy::Instant,
                    OVERLAY_EASE,
                ));
                self.stack.report(
                    self.measured.get_val().1,
                    progress,
                    drag.delta.abs() >= 10.0,
                );
            });
        }
    }

    fn interrupt(&self, input: DragInput) {
        if self.drag.get().is_some_and(|drag| drag.input == input) {
            self.cancel();
            self.settle(false);
        }
    }

    fn cancel(&self) -> Option<Drag> {
        self.touch.clear();
        if let Some(moves) = self.moves.borrow().as_ref() {
            moves.set_enabled(false);
        }
        self.dragging.set_if_changed(false);
        self.stack.report(self.measured.get_val().1, 0.0, false);
        self.drag.take()
    }

    fn release<P: Clone + 'static>(
        &self,
        input: DragInput,
        context: &DrawerContext<P>,
    ) -> anyhow::Result<()> {
        if !self.drag.get().is_some_and(|drag| drag.input == input) {
            return Ok(());
        }
        let Some(drag) = self
            .cancel()
            .filter(|drag| drag.moved && self.open.get_val())
        else {
            return Ok(());
        };
        let geometry = self.controller.geometry.get_val();
        let extent = geometry.direction.main(self.measured.get_val());
        let (overall, recent) = drag.velocities(Instant::now());
        let action = {
            let stops = self.stops.borrow();
            if stops.available() {
                let velocity = if drag.delta.abs() >= 10.0 && drag.delta * recent < 0.0 {
                    overall
                } else {
                    recent
                };
                stops.release(drag.base, drag.delta, velocity, geometry.sequential)
            } else if drag.intended
                && dismiss_without_stop(
                    extent,
                    drag.delta,
                    overall,
                    !self.controller.points.get_ref().is_empty(),
                )
            {
                Release::Close
            } else {
                Release::Return
            }
        };
        let result = match action {
            Release::Snap(point) => self
                .controller
                .propose(Some(point), DrawerChangeReason::Swipe)
                .map(|_| ()),
            Release::Close => self.dismiss(
                context,
                extent,
                drag,
                if recent == 0.0 { overall } else { recent },
            ),
            Release::Return => Ok(()),
        };
        self.settle(false);
        result
    }

    fn dismiss<P: Clone + 'static>(
        &self,
        context: &DrawerContext<P>,
        extent: f32,
        drag: Drag,
        velocity: f32,
    ) -> anyhow::Result<()> {
        let before = self.controller.active.get_val();
        let snap = !self.controller.points.get_ref().is_empty()
            && self.controller.geometry.get_val().direction.vertical();
        let previous = self.presentation.get_val();
        let generation = self.controller.generation.get();
        let mut cleared = None;
        let result = batch(|| {
            if snap && self.controller.propose(None, DrawerChangeReason::Swipe)? {
                cleared = Some(self.controller.selection_revision());
            }
            if context.is_open() && self.controller.generation.get() == generation {
                self.presentation.set_if_changed(Presentation::Drawer {
                    exit_ms: dismiss_duration(extent - drag.offset, velocity),
                });
                context.request_change(false, DrawerChangeReason::Swipe, None, None)?;
            }
            Ok(())
        });
        if self.open.get_val() && self.controller.generation.get() == generation {
            self.presentation.set_if_changed(previous);
            // A rejected or failed close must rebound to its previous selection. An
            // application publication made during that close supersedes our restoration.
            if cleared == Some(self.controller.selection_revision()) {
                let restored = self.controller.propose(before, DrawerChangeReason::Swipe);
                if result.is_ok() {
                    restored?;
                }
            }
        }
        result
    }

    fn overlay_alpha(&self, progress: f32) -> f32 {
        (1.0 - progress).max(if self.controller.points.get_ref().is_empty() {
            0.0
        } else {
            0.5
        })
    }

    fn settle(&self, instant: bool) {
        if !self.open.get_val() {
            return; // Exit samples from the current painted position even if the default stop reset.
        }
        let (offset, progress) = {
            let stops = self.stops.borrow();
            let offset = stops.offset(self.controller.active.get_val());
            (offset, stops.progress(offset, 0.0))
        };
        let animated = !instant && self.policy.get_val() != MotionPolicy::Instant;
        let policy = if animated {
            MotionPolicy::Animated(Duration::from_millis(450))
        } else {
            MotionPolicy::Instant
        };
        batch(|| {
            self.position_target
                .set_if_changed((offset, policy, POPUP_EASE));
            self.dimming_target.set_if_changed((
                self.overlay_alpha(progress),
                policy,
                OVERLAY_EASE,
            ));
        });
    }
}
