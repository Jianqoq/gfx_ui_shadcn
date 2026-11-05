//! Scroll movement and the source 180ms autoscrolling flag use native Motion bindings.
//! Commands, cancellation and owner teardown never sample a component-local clock.
use super::Link;
use gfx_ui::{
    build::BuildContext,
    elements::ScrollControllerY,
    ids::ElementId,
    motion::{
        Ease,
        binding::{NumberMotion, property::Keyframe},
    },
};
use std::{cell::Cell, rc::Rc, time::Duration};
#[derive(Clone)]
pub(super) struct ScrollMotion {
    movement: NumberMotion,
    expiry: NumberMotion,
    active: Rc<Cell<Option<f32>>>,
    control: ScrollControllerY,
    alive: Rc<Cell<bool>>,
}
impl ScrollMotion {
    pub fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        control: ScrollControllerY,
        link: Link,
    ) -> gfx_ui::errors::Result<Self> {
        let active = Rc::new(Cell::new(None));
        let controller = control.clone();
        let alive = Rc::new(Cell::new(true));
        let running = active.clone();
        let live = alive.clone();
        let (id, movement) = ctx
            .motion_manager
            .binding(owner, Duration::ZERO)
            .property(
                [
                    Keyframe {
                        time: 0.,
                        value: 0.0.into(),
                    },
                    Keyframe {
                        time: 1.,
                        value: 0.0.into(),
                    },
                ],
                move |position| {
                    if live.get()
                        && let Some(target) = running.get()
                    {
                        controller
                            .set_offset(position)
                            .expect("finite Motion track is clamped by the native controller");
                        if position == target {
                            running.set(None);
                        }
                    }
                },
            )
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        let live = alive.clone();
        let (id, expiry) = ctx
            .motion_manager
            .binding(owner, Duration::ZERO)
            .property(
                [
                    Keyframe {
                        time: 0.,
                        value: 0.0.into(),
                    },
                    Keyframe {
                        time: 1.,
                        value: 1.0.into(),
                    },
                ],
                move |phase| {
                    if live.get()
                        && phase >= 1.
                        && let Some(inner) = link.borrow().as_ref().and_then(std::rc::Weak::upgrade)
                    {
                        inner.autoscrolling.set_if_changed(false);
                    }
                },
            )
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        Ok(Self {
            movement,
            expiry,
            active,
            alive,
            control,
        })
    }
    pub fn cancel_movement(&self) {
        self.active.set(None);
        self.movement.cancel();
    }
    pub fn finish_movement(&self) -> anyhow::Result<()> {
        if let Some(target) = self.active.replace(None) {
            self.control.set_offset(target)?;
        }
        self.movement.cancel();
        Ok(())
    }
    pub fn retire(&self) {
        self.alive.set(false);
        self.cancel_movement();
        self.expiry.cancel();
    }
    pub fn scroll(&self, from: f32, to: f32) -> anyhow::Result<()> {
        self.active.set(Some(to));
        anyhow::ensure!(
            self.movement.animate(
                Ease::CubicBezier(0.25, 0.1, 0.25, 1.),
                Duration::from_millis(300),
                Duration::ZERO,
                [
                    Keyframe {
                        time: 0.,
                        value: from.into()
                    },
                    Keyframe {
                        time: 1.,
                        value: to.into()
                    }
                ]
            ),
            "native scroll Motion owner has retired"
        );
        Ok(())
    }
    pub fn mark_autoscrolling(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.expiry.animate(
                Ease::Linear,
                Duration::from_millis(180),
                Duration::ZERO,
                [
                    Keyframe {
                        time: 0.,
                        value: 0.0.into()
                    },
                    Keyframe {
                        time: 1.,
                        value: 1.0.into()
                    }
                ]
            ),
            "native autoscrolling Motion owner has retired"
        );
        Ok(())
    }
}
