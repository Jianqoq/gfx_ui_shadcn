//! The model supplies an authored path. gfx_ui Motion schedules and interpolates it.
use super::*;
use crate::carousel::dynamics::Path;
use gfx_ui::motion::{
    Ease,
    binding::{NumberMotion, property::Keyframe},
};
use std::time::Duration;

pub(super) struct Playback {
    position: NumberMotion,
    velocity: NumberMotion,
}
impl Playback {
    pub fn new(ctx: &mut BuildContext, owner: ElementId, api: CarouselApi) -> Self {
        let velocity = {
            let api = api.clone();
            binding(
                ctx,
                owner,
                move |velocity| {
                    if let Ok(model) = api.model()
                        && model.0.end.get().is_some()
                    {
                        model.0.velocity.set(f64::from(velocity));
                    }
                },
                || {},
            )
        };
        let sampled_epoch = Rc::new(Cell::new(0));
        let current_epoch = sampled_epoch.clone();
        let sampling = api.clone();
        let position = binding(
            ctx,
            owner,
            move |position| {
                if let Ok(model) = sampling.model()
                    && model.0.end.get().is_some()
                {
                    current_epoch.set(model.0.epoch.get());
                    if let Err(error) = model.publish_position(f64::from(position), true) {
                        model.stop();
                        model.0.error.report(error);
                    }
                }
            },
            move || {
                if let Ok(model) = api.model()
                    && let Err(error) = model.complete_motion(sampled_epoch.get())
                {
                    model.0.error.report(error);
                }
            },
        );
        Self { position, velocity }
    }
    fn play(&self, path: Path) -> anyhow::Result<()> {
        let ease = Ease::Linear;
        let delay = Duration::ZERO;
        anyhow::ensure!(
            self.position
                .animate(ease, path.duration, delay, path.position)
                && self
                    .velocity
                    .animate(ease, path.duration, delay, path.velocity),
            "Carousel Motion path could not be scheduled"
        );
        Ok(())
    }
    fn stop(&self) {
        self.position.cancel();
        self.velocity.cancel();
    }
}

fn binding(
    ctx: &mut BuildContext,
    owner: ElementId,
    apply: impl Fn(f32) + 'static,
    complete: impl Fn() + 'static,
) -> NumberMotion {
    let (id, trigger) = ctx
        .motion_manager
        .binding(owner, Duration::ZERO)
        .property(
            [
                Keyframe {
                    time: 0.0,
                    value: 0.0.into(),
                },
                Keyframe {
                    time: 1.0,
                    value: 0.0.into(),
                },
            ],
            apply,
        )
        .on_complete(complete)
        .build_with_trigger();
    ctx.motion_manager.pause_animation(id);
    trigger
}

impl Model {
    pub(super) fn drive(&self, response: Response) -> anyhow::Result<bool> {
        let geometry = self.0.geometry.borrow();
        let mut goal = response.target;
        if !geometry.looping && (!response.dragging || self.0.instant.get()) {
            goal = geometry.constrain(goal);
        }

        self.0.target.set(goal);
        let position = self.0.position.get();
        if response.duration == 0.0
            || self.0.instant.get()
            || goal == position && self.0.velocity.get() == 0.0
        {
            drop(geometry);
            self.stop();
            if goal != position {
                self.publish_position(goal, true)?;
            }
            return Ok(goal != position);
        }
        let path = Path::author(
            Sample {
                position,
                velocity: self.0.velocity.get(),
            },
            response,
            &geometry,
        );
        drop(geometry);
        self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
        self.0.end.set(Some(path.end));
        let result = self.0.playback.borrow().as_ref().unwrap().play(path);
        if let Err(error) = result {
            self.stop();
            return Err(error);
        }
        self.0.redraw.set(true);
        Ok(true)
    }

    pub(super) fn stop(&self) {
        let active = self.0.end.take().is_some();
        self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
        self.0.velocity.set(0.0);
        if active && let Some(playback) = self.0.playback.borrow().as_ref() {
            playback.stop();
        }
    }

    fn complete_motion(&self, epoch: u64) -> anyhow::Result<()> {
        // An overshoot may pass the destination before settling. Only Motion's completion
        // can settle the track, and a reentrant Scroll callback may already have retargeted it.
        if epoch != self.0.epoch.get() {
            return Ok(());
        }
        let Some(end) = self.0.end.take() else {
            return Ok(());
        };
        self.0.velocity.set(0.0);
        self.publish_position(end, true)?;
        if epoch == self.0.epoch.get() && self.0.drag.get().is_none() {
            self.emit(CarouselEvent::Settle)?;
        }
        Ok(())
    }
}
