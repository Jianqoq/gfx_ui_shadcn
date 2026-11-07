//! Native CSS timing and interrupted panel transitions.
use super::super::NavigationMenuActivationDirection as DirectionOfTravel;
use super::{Bindings, Model, Theme};
use crate::motion;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::{Ease, MotionPolicy, binding::property::Keyframe},
    var::{StateCell, batch},
};
use std::{rc::Rc, time::Duration};

pub(super) const OPEN_EASE: Ease = Ease::CubicBezier(0.22, 1.0, 0.36, 1.0);
pub(super) const OPEN_TIME: Duration = Duration::from_millis(350);
const CLOSE_TIME: Duration = Duration::from_millis(150);
pub(super) const POSITION_TIME: Duration = Duration::from_millis(300);

pub(super) fn timed(policy: MotionPolicy, duration: Duration) -> MotionPolicy {
    match policy {
        MotionPolicy::Instant => MotionPolicy::Instant,
        _ => MotionPolicy::Animated(duration),
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(in crate::navigation_menu) struct Displayed {
    pub active: Option<ElementId>,
    pub outgoing: Option<ElementId>,
    pub direction: DirectionOfTravel,
}

#[derive(Default)]
pub(in crate::navigation_menu) struct Presentation {
    pub panels: StateCell<Displayed>,
    pub fade: StateCell<f32>,
    pub slide: StateCell<f32>,
}

pub(super) fn bind_presentation<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    id: ElementId,
    theme: &Theme,
    model: &Rc<Model<T>>,
    b: &Bindings,
) {
    let visual = model.presentation.clone();
    let active = model.active_panel.clone();
    let policy = theme.motion.clone();
    let fade = b.cell([active.dependency(), policy.dependency()], move || {
        if active.get_val().is_some() {
            (1.0, timed(policy.get_val(), OPEN_TIME), OPEN_EASE)
        } else {
            (0.0, timed(policy.get_val(), CLOSE_TIME), motion::CSS_EASE)
        }
    });
    let output = motion::bind_target(ctx, id, b, fade.as_state());
    let v = visual.clone();
    b.watch(&output, move |value| v.fade.set_if_changed(value));

    let v = visual.clone();
    let frames = [
        Keyframe {
            time: 0.0,
            value: 0.0.into(),
        },
        Keyframe {
            time: 1.0,
            value: 1.0.into(),
        },
    ];
    let (id, slide) = ctx
        .motion_manager
        .binding(id, Duration::ZERO)
        .property(frames.clone(), move |value| v.slide.set_if_changed(value))
        .build_with_trigger();
    ctx.motion_manager.pause_animation(id);
    let active = model.active_panel.clone();
    let dir = model.activation_direction.clone();
    let input = b.cell([active.dependency(), dir.dependency()], move || {
        (active.get_val(), dir.get_val())
    });
    let policy = theme.motion.clone();
    let v = visual.clone();
    let animate = slide.clone();
    b.watch(input.as_state(), move |(active, direction)| {
        let prior = v.panels.get_val();
        if prior.active == active {
            return;
        }
        let switching =
            prior.active.is_some() && active.is_some() && policy.get_val() != MotionPolicy::Instant;
        batch(|| {
            animate.cancel();
            v.panels.set(Displayed {
                active,
                outgoing: (switching || active.is_none())
                    .then_some(prior.active)
                    .flatten(),
                direction,
            });
            v.slide.set_if_changed(if switching { 0.0 } else { 1.0 });
            if switching {
                animate.animate(OPEN_EASE, OPEN_TIME, Duration::ZERO, frames.clone());
            }
        });
    });
    b.on_retire(move || {
        slide.cancel();
    });
    let v = visual.clone();
    b.watch(&visual.slide, move |progress| {
        let p = v.panels.get_val();
        if progress == 1.0 && p.active.is_some() && p.outgoing.is_some() {
            v.panels.set(Displayed {
                outgoing: None,
                ..p
            });
        }
    });
    let v = visual.clone();
    let (fade, active) = (visual.fade.clone(), model.active_panel.clone());
    let finished = b.cell([fade.dependency(), active.dependency()], move || {
        active.get_val().is_none() && fade.get_val() == 0.0
    });
    b.watch(finished.as_state(), move |finished| {
        if finished && v.panels.get_val().outgoing.is_some() {
            v.panels.set(Displayed::default());
        }
    });
}
