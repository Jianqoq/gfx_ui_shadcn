//! Physical mounting and source CSS keyframes are independent of the logical Item value.
use super::{AccordionContentStatus, model::Model};
use gfx_ui::{
    animation::{PropertyAnimationTrigger, VisualTransition, property::Keyframe},
    build::BuildContext,
    elements::DynMutationOutcome,
    lib::taffy::Dimension,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};

pub(super) struct Lifecycle {
    pub phase: Cell<AccordionContentStatus>,
    pub serial: Cell<u64>,
    pub body: Cell<Option<gfx_ui::ids::ElementId>>,
    pub candidate: Cell<Option<gfx_ui::ids::ElementId>>,
    pub mounted: Cell<bool>,
    pub natural: Cell<Option<(f32, f32)>>,
    pub visible: StateCell<bool>,
    pub height: StateCell<Dimension>,
    pub progress: Cell<f32>,
    pub animation: RefCell<Option<PropertyAnimationTrigger>>,
    epoch: Cell<u64>,
    sampled_epoch: Cell<u64>,
    completed: Cell<Option<u64>>,
    observed: Cell<bool>,
    initial_open: Cell<bool>,
    pub skip_open: Cell<bool>,
}
impl Default for Lifecycle {
    fn default() -> Self {
        Self {
            phase: Cell::new(AccordionContentStatus::Unmounted),
            serial: Cell::new(0),
            body: Cell::new(None),
            candidate: Cell::new(None),
            mounted: Cell::new(false),
            natural: Cell::new(None),
            visible: StateCell::new(false),
            height: StateCell::new(Dimension::length(0.0)),
            progress: Cell::new(0.0),
            animation: RefCell::default(),
            epoch: Cell::new(0),
            sampled_epoch: Cell::new(0),
            completed: Cell::new(None),
            observed: Cell::new(false),
            initial_open: Cell::new(false),
            skip_open: Cell::new(false),
        }
    }
}
impl Model {
    pub fn init_timeline(&self, ctx: &mut BuildContext) {
        let weak = self.context();
        let done = self.context();
        let (id, trigger) = ctx
            .animation_manager
            .builder(self.0.owner, Duration::from_millis(200))
            .property(
                [
                    Keyframe {
                        time: 0.0,
                        value: 0.0.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: 1.0.into(),
                    },
                ],
                move |p| {
                    if let Ok(model) = weak.model() {
                        let l = &model.0.lifecycle;
                        l.sampled_epoch.set(l.epoch.get());
                        l.progress.set(p);
                        model.apply_height();
                    }
                },
            )
            .on_complete(move || {
                if let Ok(model) = done.model() {
                    model
                        .0
                        .lifecycle
                        .completed
                        .set(Some(model.0.lifecycle.sampled_epoch.get()));
                    model.invalidate();
                }
            })
            .build_with_trigger();
        ctx.animation_manager.pause_animation(id);
        self.0.lifecycle.animation.replace(Some(trigger));
    }
    fn cancel(&self) {
        let l = &self.0.lifecycle;
        l.epoch.set(l.epoch.get().wrapping_add(1));
        l.completed.set(None);
        if let Some(track) = l.animation.borrow().as_ref() {
            track.cancel();
        }
    }
    fn apply_height(&self) {
        let l = &self.0.lifecycle;
        if matches!(
            l.phase.get(),
            AccordionContentStatus::Entering | AccordionContentStatus::Exiting
        ) {
            let height = l.natural.get().map_or(0.0, |size| size.1) * l.progress.get();
            l.height.set_if_changed(Dimension::length(height));
        }
    }
    fn open_idle(&self) {
        self.cancel();
        let l = &self.0.lifecycle;
        l.phase.set(AccordionContentStatus::Open);
        l.progress.set(1.0);
        l.height.set_if_changed(Dimension::auto());
        l.visible.set_if_changed(true);
    }
    fn enter(&self) {
        let l = &self.0.lifecycle;
        // Dynamic children can commit between prepare and post-layout measurement. Both entry
        // paths must consume the same first-open/search flags; otherwise initially open panels
        // accidentally start a keyframe from the measurement path before the next prepare.
        let skip = l.initial_open.replace(false) | l.skip_open.replace(false);
        if self.0.theme.motion.get_val() == VisualTransition::Instant || skip {
            self.open_idle();
        } else if l.natural.get().is_some() {
            self.start(true);
        } else {
            l.phase.set(AccordionContentStatus::Mounting);
            l.visible.set_if_changed(true);
        }
    }
    fn start(&self, open: bool) {
        self.cancel();
        let l = &self.0.lifecycle;
        // Official CSS keyframes restart at their authored endpoint even on reversal. They are
        // not CSS transitions: shortening or continuing the sampled height changes the source.
        l.phase.set(if open {
            AccordionContentStatus::Entering
        } else {
            AccordionContentStatus::Exiting
        });
        l.visible.set_if_changed(true);
        let (from, to) = if open { (0.0, 1.0) } else { (1.0, 0.0) };
        l.progress.set(from);
        self.apply_height();
        if let Some(track) = l.animation.borrow().as_ref() {
            track.animate(
                |time| crate::motion::ease(time, 0.0, 0.58),
                Duration::from_millis(200),
                Duration::ZERO,
                [
                    Keyframe {
                        time: 0.0,
                        value: from.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: to.into(),
                    },
                ],
            );
        }
        self.invalidate();
    }
    fn remove(&self) -> anyhow::Result<()> {
        let l = &self.0.lifecycle;
        if l.phase.get() == AccordionContentStatus::Removing {
            return Ok(());
        }
        self.cancel();
        l.visible.set_if_changed(false);
        l.height.set_if_changed(Dimension::length(0.0));
        let serial = l.serial.get().wrapping_add(1);
        let ticket = self.0.slot.clear()?;
        l.serial.set(serial);
        l.phase.set(AccordionContentStatus::Removing);
        let weak = self.context();
        ticket.on_complete(move |outcome| {
            if let Ok(model) = weak.model()
                && model.0.lifecycle.serial.get() == serial
            {
                let l = &model.0.lifecycle;
                l.body.set(None);
                l.candidate.set(None);
                l.mounted.set(false);
                l.natural.set(None);
                l.phase
                    .set(if matches!(outcome, DynMutationOutcome::Rejected { .. }) {
                        AccordionContentStatus::Failed
                    } else {
                        AccordionContentStatus::Unmounted
                    });
                model.invalidate();
            }
        });
        Ok(())
    }
    fn closed_idle(&self, retained: bool) -> anyhow::Result<()> {
        self.cancel();
        let l = &self.0.lifecycle;
        l.visible.set_if_changed(false);
        l.height.set_if_changed(Dimension::length(0.0));
        l.progress.set(0.0);
        let item = self.0.config.borrow().item.clone();
        if let Some(item) = item {
            item.panel_finished_closing(self.0.owner)?;
        }
        if retained {
            l.phase.set(AccordionContentStatus::Retained);
            Ok(())
        } else {
            self.remove()
        }
    }
    pub fn prepare(&self, _ctx: &mut BuildContext) -> anyhow::Result<()> {
        if !self.0.alive.get() || self.0.config.borrow().item.is_none() {
            return Ok(());
        }
        let reading = self.reading()?;
        self.0.reading.set_if_changed(reading);
        let retained = self.retention(reading);
        let l = &self.0.lifecycle;
        if !l.observed.replace(true) {
            l.initial_open.set(reading.open);
        }
        let instant = self.0.theme.motion.get_val() == VisualTransition::Instant;
        match l.phase.get() {
            AccordionContentStatus::Failed => {
                if !reading.open {
                    self.remove()?;
                }
                return Ok(());
            }
            AccordionContentStatus::Removing => return Ok(()),
            AccordionContentStatus::Unmounted => {
                if reading.open || retained {
                    let factory = self.0.factory.borrow().clone().ok_or_else(|| {
                        anyhow::anyhow!("AccordionContent requires a body factory")
                    })?;
                    let serial = l.serial.get().wrapping_add(1);
                    l.serial.set(serial);
                    l.candidate.set(None);
                    l.mounted.set(false);
                    l.phase.set(AccordionContentStatus::Mounting);
                    l.visible.set_if_changed(reading.open);
                    factory(&self.0.slot, self.clone(), serial)?;
                }
                return Ok(());
            }
            AccordionContentStatus::Mounting => {
                // A mutation may commit a reservation after its application setup was skipped.
                // Retire that empty physical candidate before honoring a newly reopened value.
                if l.mounted.get() && l.body.get().is_none() {
                    return self.remove();
                }
                if !reading.open && !retained {
                    return self.remove();
                }
                if !l.mounted.get() {
                    return Ok(());
                }
                if !reading.open {
                    return self.closed_idle(true);
                }
                l.visible.set_if_changed(true);
                self.enter();
            }
            AccordionContentStatus::Open | AccordionContentStatus::Entering if !reading.open => {
                l.initial_open.set(false);
                l.skip_open.set(false);
                if instant || l.natural.get().is_none() {
                    self.closed_idle(retained)?;
                } else {
                    self.start(false);
                }
            }
            AccordionContentStatus::Retained | AccordionContentStatus::Exiting if reading.open => {
                self.enter();
            }
            AccordionContentStatus::Retained if !retained => return self.remove(),
            _ => {}
        }
        let complete = l
            .completed
            .take()
            .is_some_and(|epoch| epoch == l.epoch.get());
        if instant || complete {
            match l.phase.get() {
                AccordionContentStatus::Entering => self.open_idle(),
                AccordionContentStatus::Exiting => self.closed_idle(retained)?,
                _ => {}
            }
        }
        Ok(())
    }
    /// Called after the native body has final width. Height animation never constrains the body
    /// being measured; resizing updates the natural target without restarting the same keyframe.
    pub fn measure(&self, tree: &gfx_ui::layout::LayoutTree) -> anyhow::Result<bool> {
        let l = &self.0.lifecycle;
        if !self.0.alive.get() || !l.visible.get_val() {
            return Ok(false);
        }
        let Some(body) = l.body.get().filter(|id| tree.has_node(*id)) else {
            return Ok(false);
        };
        let size = tree.size(body)?;
        anyhow::ensure!(
            size.0.is_finite() && size.1.is_finite() && size.0 >= 0.0 && size.1 >= 0.0,
            "AccordionContent body must have finite non-negative dimensions"
        );
        let height = l.height.get_val();
        l.natural.set(Some(size));
        if l.phase.get() == AccordionContentStatus::Mounting && self.reading()?.open {
            self.enter();
        } else {
            self.apply_height();
        }
        Ok(height != l.height.get_val())
    }
}

#[cfg(test)]
mod tests;
