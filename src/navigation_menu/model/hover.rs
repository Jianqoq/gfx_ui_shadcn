//! Hover timing and the shared safe polygon, owned by the native window.
use super::{ActivationSource, MemberKind, Model, Reason};
use crate::hover_corridor::{Corridor, Outcome, Sample};
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger, PointerObserver},
    ids::ElementId,
    interaction::WindowPointer,
};
use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Task {
    Open(ElementId),
    Close(ElementId),
}

#[derive(Default)]
pub(super) struct Hover {
    timer: RefCell<Option<FrameCallbackTrigger>>,
    observer: RefCell<Option<PointerObserver>>,
    pending: Cell<Option<Task>>,
    over: Cell<Option<ElementId>>,
    last_point: Cell<Option<(f64, f64)>>,
    opened_at: Cell<Option<Instant>>,
    origin: Cell<Option<Instant>>,
    corridor: RefCell<Option<Corridor>>,
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn install_hover(
        self: &std::rc::Rc<Self>,
        ctx: &mut BuildContext,
    ) -> anyhow::Result<()> {
        let menu = self.context();
        self.hover
            .timer
            .replace(Some(ctx.frame_callback(self.root, move || {
                if let Ok(model) = menu.model() {
                    model.fire_hover()?;
                }
                Ok(())
            })?));
        let menu = self.context();
        self.hover
            .observer
            .replace(Some(ctx.pointer_observer(self.root, move |pointer| {
                if let Ok(model) = menu.model() {
                    model.pointer_moved(pointer)?;
                }
                Ok(())
            })?));
        Ok(())
    }

    fn cancel_hover_task(&self) {
        self.hover.pending.set(None);
        if let Some(timer) = self.hover.timer.borrow().as_ref() {
            timer.cancel();
        }
    }

    pub(super) fn retire_hover(&self) {
        self.cancel_hover_task();
        self.hover.over.set(None);
        self.hover.last_point.set(None);
        self.hover.opened_at.set(None);
        self.hover.origin.set(None);
        self.hover.corridor.borrow_mut().take();
        self.update_hover_observer();
    }

    fn update_hover_observer(&self) {
        if let Some(observer) = self.hover.observer.borrow().as_ref() {
            observer.set_enabled(
                self.hover.over.get().is_some()
                    || self.hover.pending.get().is_some()
                    || self.hover.opened_at.get().is_some(),
            );
        }
    }

    fn arm_hover(&self, task: Task, delay: Duration) -> anyhow::Result<()> {
        self.cancel_hover_task();
        anyhow::ensure!(
            self.hover
                .timer
                .borrow()
                .as_ref()
                .is_some_and(|timer| timer.request_after(delay)),
            "NavigationMenu hover timer has retired",
        );
        self.hover.pending.set(Some(task));
        self.update_hover_observer();
        Ok(())
    }

    fn fire_hover(&self) -> anyhow::Result<()> {
        match self.hover.pending.take() {
            Some(Task::Open(id)) if self.hover.over.get() == Some(id) => self.select_hover(id)?,
            Some(Task::Close(id)) if self.active_trigger.get_val() == Some(id) => {
                self.request(None, Reason::TriggerHover, Some(id), None)?;
            }
            _ => {}
        }
        self.update_hover_observer();
        Ok(())
    }

    pub(super) fn accept_hover_transition(&self, reason: Reason, open: bool) {
        self.cancel_hover_task();
        self.hover.corridor.borrow_mut().take();
        if reason == Reason::TriggerHover && open {
            self.hover.opened_at.set(Some(Instant::now()));
        } else {
            self.hover.opened_at.set(None);
        }
        self.update_hover_observer();
    }

    pub(super) fn protect_hover_click(&self, source: ActivationSource) -> bool {
        matches!(source, ActivationSource::Pointer { .. })
            && self
                .hover
                .opened_at
                .get()
                .is_some_and(|time| time.elapsed() < Duration::from_millis(500))
    }

    fn select_hover(&self, id: ElementId) -> anyhow::Result<()> {
        if let Some(entry) = self.member(id).filter(|entry| !entry.disabled.get_val())
            && let MemberKind::Trigger(value) = &entry.kind
        {
            self.request(Some(value.clone()), Reason::TriggerHover, Some(id), None)?;
        }
        Ok(())
    }

    pub fn hover_enter(&self, id: ElementId, pointer: WindowPointer<'_>) -> anyhow::Result<()> {
        if self.member(id).is_none_or(|entry| entry.disabled.get_val()) {
            return Ok(());
        }
        self.cancel_hover_task();
        self.hover.over.set(Some(id));
        self.hover.corridor.borrow_mut().take();
        self.hover
            .last_point
            .set(Some((pointer.position.0.into(), pointer.position.1.into())));
        let config = self.config()?;
        if self.active_trigger.get_val() == Some(id) {
            self.update_hover_observer();
            return Ok(());
        }
        if config.state.value.get_ref().is_some() || config.delay.is_zero() {
            self.select_hover(id)?;
        } else {
            self.arm_hover(Task::Open(id), config.delay)?;
        }
        self.update_hover_observer();
        Ok(())
    }

    pub fn hover_leave(&self, id: ElementId, pointer: WindowPointer<'_>) -> anyhow::Result<()> {
        if self.hover.over.get() != Some(id) {
            return Ok(());
        }
        self.hover.over.set(None);
        self.cancel_hover_task();
        if self.active_trigger.get_val() == Some(id)
            && self.hover.opened_at.get().is_some()
            && let Some(placement) = self.placement.get_val()
        {
            let point = (pointer.position.0.into(), pointer.position.1.into());
            self.hover.origin.set(Some(Instant::now()));
            self.hover
                .corridor
                .replace(Some(Corridor::new(point, placement.side)));
            self.sample_corridor(id, pointer, true)?;
        }
        self.update_hover_observer();
        Ok(())
    }

    fn pointer_moved(&self, pointer: WindowPointer<'_>) -> anyhow::Result<()> {
        let point: (f64, f64) = (pointer.position.0.into(), pointer.position.1.into());
        let last = self.hover.last_point.replace(Some(point));
        if let Some(id) = self.hover.over.get()
            && self.hover.pending.get() == Some(Task::Open(id))
            && last
                .is_none_or(|last| (point.0 - last.0).powi(2) + (point.1 - last.1).powi(2) >= 2.0)
        {
            self.arm_hover(Task::Open(id), self.config()?.delay)?;
        }
        if let Some(id) = self.active_trigger.get_val()
            && self.hover.opened_at.get().is_some()
        {
            if pointer.is_within(self.popup) || pointer.is_within(id) {
                self.hover.corridor.borrow_mut().take();
                if self.hover.pending.get() == Some(Task::Close(id)) {
                    self.cancel_hover_task();
                }
            } else if self.hover.corridor.borrow().is_some() {
                self.sample_corridor(id, pointer, false)?;
            } else if self.hover.pending.get().is_none() {
                self.arm_hover(Task::Close(id), self.config()?.close_delay)?;
            }
        }
        self.update_hover_observer();
        Ok(())
    }

    fn sample_corridor(
        &self,
        id: ElementId,
        pointer: WindowPointer<'_>,
        leave: bool,
    ) -> anyhow::Result<()> {
        let outcome = self
            .anchor
            .get_val()
            .zip(self.bounds.get_val())
            .and_then(|(a, b)| {
                let over = pointer.is_within(self.popup);
                self.hover.corridor.borrow_mut().as_mut().map(|corridor| {
                    corridor.sample(
                        a,
                        b,
                        Sample {
                            point: (pointer.position.0.into(), pointer.position.1.into()),
                            time: self
                                .hover
                                .origin
                                .get()
                                .map_or(0.0, |start| start.elapsed().as_secs_f64() * 1000.0),
                            leave,
                            over_reference: pointer.is_within(id),
                            over_popup: over,
                            related_popup: over,
                        },
                    )
                })
            });
        if outcome == Some(Outcome::Keep) {
            return Ok(());
        }
        if outcome != Some(Outcome::Wait) {
            self.hover.corridor.borrow_mut().take();
        }
        self.arm_hover(Task::Close(id), self.config()?.close_delay)?;
        Ok(())
    }
}
