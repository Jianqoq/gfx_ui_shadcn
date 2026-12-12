//! One retained hover transaction controller; geometry is delegated to the pure corridor module.
use super::{PopoverHoverOptions, Task, TaskKind};
use crate::{
    dialog::{DialogChangeReason, DialogStatus, PopupKind, model::Model},
    hover_corridor::{Corridor, Outcome, Sample},
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::{PointerDevice, WindowPointer},
    var::StateCell,
};
use std::time::{Duration, Instant};
impl<P: Clone + 'static> Model<P> {
    pub(in crate::dialog) fn init_hover(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> anyhow::Result<()> {
        if self.0.hover.borrow().timer.is_some() {
            return Ok(());
        }
        let weak = self.context();
        let timer = ctx.frame_callback(owner, move || {
            if let Ok(model) = weak.model() {
                model.fire_hover()
            } else {
                Ok(())
            }
        })?;
        let weak = self.context();
        let observer = ctx.pointer_observer(owner, move |pointer| {
            if let Ok(model) = weak.model() {
                model.hover_move(pointer)
            } else {
                Ok(())
            }
        })?;
        let mut h = self.0.hover.borrow_mut();
        h.timer = Some(timer);
        h.observer = Some(observer);
        Ok(())
    }
    pub(in crate::dialog) fn is_hover_open(&self) -> bool {
        self.0.kind.get() == PopupKind::Popover
            && self.effective_open()
            && self.0.lifecycle.reason.get_val() == DialogChangeReason::TriggerHover
    }
    pub(in crate::dialog) fn cancel_hover_open(&self) {
        let mut hover = self.0.hover.borrow_mut();
        hover.cancel_timer();
        hover.corridor = None;
        hover.blocked = true;
        drop(hover);
        self.update_hover_listener();
    }
    // Tooltip focus-opened content still participates in the source hover-close policy.
    // Its always-passive focus policy is independent of Popover's hover/press takeover.
    pub(in crate::dialog) fn can_hover_close(&self) -> bool {
        self.effective_open() && (self.0.kind.get().passive() || self.is_hover_open())
    }
    pub(in crate::dialog) fn patient_hover_click(&self) -> bool {
        self.is_hover_open()
            && self
                .0
                .hover
                .borrow()
                .patient
                .is_some_and(|time| time.elapsed() < Duration::from_millis(500))
    }
    pub(in crate::dialog) fn hover_accepted(&self, next: bool, reason: DialogChangeReason) {
        let mut h = self.0.hover.borrow_mut();
        h.cancel_timer();
        h.corridor = None;
        if reason == DialogChangeReason::TriggerHover {
            h.patient = Some(Instant::now());
        }
        if !next {
            h.blocked = true;
            h.over_popup = false;
        }
        drop(h);
        self.update_hover_listener();
    }
    pub(in crate::dialog) fn sync_hover_open(&self) {
        let open = self.state().open.get_val();
        let mut h = self.0.hover.borrow_mut();
        if h.seen_open && !open {
            h.cancel_timer();
            h.corridor = None;
            h.over_popup = false;
            h.blocked = true;
        }
        h.seen_open = open;
    }
    pub(in crate::dialog) fn retire_hover(&self) {
        self.0.hover.borrow_mut().clear();
    }
    pub(super) fn hover_entry(&self, id: ElementId) -> Option<(u64, PopoverHoverOptions)> {
        let entries = self.0.triggers.borrow();
        let entry = entries.get(&id)?;
        let options = entry.hover.as_ref()?.get_val();
        (options.enabled
            && !entry.disabled.get_val()
            && entry.geometry.as_ref()?.get_val().is_some())
        .then_some((entry.lease, options))
    }
    pub(super) fn hover_trigger_at(&self, pointer: WindowPointer<'_>) -> Option<ElementId> {
        self.0
            .triggers
            .borrow()
            .keys()
            .copied()
            .find(|id| self.hover_entry(*id).is_some() && pointer.is_within(*id))
    }
    pub(in crate::dialog) fn hover_entry_changed(&self, id: ElementId) {
        let valid = self.hover_entry(id);
        let mut h = self.0.hover.borrow_mut();
        if h.pending
            .is_some_and(|task| task.id == id && valid.is_none_or(|(lease, _)| lease != task.lease))
        {
            h.cancel_timer();
        }
        if valid.is_none() {
            if h.over_trigger == Some(id) {
                h.over_trigger = None;
            }
            if h.over_touch_trigger == Some(id) {
                h.over_touch_trigger = None;
            }
            if self.state().trigger.get_val() == Some(id) {
                h.corridor = None;
                h.over_popup = false;
            }
        }
        drop(h);
        self.update_hover_listener();
    }
    pub(super) fn update_hover_listener(&self) {
        let h = self.0.hover.borrow();
        let id = h
            .over_trigger
            .or(h.over_touch_trigger)
            .or(h.pending.map(|task| task.id))
            .or_else(|| {
                (h.over_popup || h.corridor.is_some())
                    .then(|| self.state().trigger.get_val())
                    .flatten()
            });
        if let Some(observer) = &h.observer {
            observer.set_enabled(id.is_some_and(|id| self.hover_entry(id).is_some()));
        }
    }
    fn arm_hover(&self, kind: TaskKind, id: ElementId, delay: Duration) -> anyhow::Result<()> {
        let Some((lease, _)) = self.hover_entry(id) else {
            return Ok(());
        };
        let mut h = self.0.hover.borrow_mut();
        h.cancel_timer();
        anyhow::ensure!(
            h.timer
                .as_ref()
                .is_some_and(|timer| timer.request_after(delay)),
            "hover timer has retired or its deadline is invalid"
        );
        h.pending = Some(Task { kind, id, lease });
        drop(h);
        self.update_hover_listener();
        Ok(())
    }
    fn fire_hover(&self) -> anyhow::Result<()> {
        let Some(task) = self.0.hover.borrow_mut().pending.take() else {
            return Ok(());
        };
        if self
            .hover_entry(task.id)
            .is_none_or(|(lease, _)| lease != task.lease)
        {
            self.update_hover_listener();
            return Ok(());
        }
        match task.kind {
            TaskKind::Open => {
                let h = self.0.hover.borrow();
                let allowed = !h.blocked
                    && h.over_trigger == Some(task.id)
                    && (!self.state().open.get_val()
                        || self.state().trigger.get_val() != Some(task.id));
                let entry_point = h.entry_point;
                drop(h);
                if allowed {
                    self.request_hover_open(task.id, entry_point)?;
                }
            }
            TaskKind::Close => {
                if self.0.kind.get().passive() || self.can_hover_close() {
                    self.request(false, DialogChangeReason::TriggerHover, None, None, None)?;
                }
            }
            TaskKind::Corridor => {
                self.0.hover.borrow_mut().corridor = None;
                if self.can_hover_close() {
                    self.queue_hover_close()?;
                }
            }
        }
        self.update_hover_listener();
        Ok(())
    }
    pub(super) fn queue_hover_close(&self) -> anyhow::Result<()> {
        if !self.can_hover_close() {
            return Ok(());
        }
        let Some(id) = self.state().trigger.get_val() else {
            return Ok(());
        };
        let Some((_, options)) = self.hover_entry(id) else {
            return Ok(());
        };
        {
            let mut h = self.0.hover.borrow_mut();
            h.corridor = None;
            if h.pending.is_some_and(|task| task.kind == TaskKind::Close) {
                return Ok(());
            }
            h.cancel_timer();
        }
        if options.close_delay.is_zero() {
            self.request(false, DialogChangeReason::TriggerHover, None, None, None)?;
        } else {
            self.arm_hover(TaskKind::Close, id, options.close_delay)?;
        }
        self.update_hover_listener();
        Ok(())
    }
    fn touch_hover(&self, pointer: WindowPointer<'_>) -> bool {
        self.0.kind.get() == PopupKind::HoverCard && pointer.device() == PointerDevice::Touch
    }

    fn sample_inline_point(&self, id: ElementId, point: (f32, f32)) {
        let triggers = self.0.triggers.borrow();
        let sample = triggers
            .get(&id)
            .and_then(|trigger| trigger.inline_lines.as_ref())
            .and_then(|source| {
                source
                    .get_ref()
                    .as_ref()
                    .map(|lines| (id, lines.sample(point)))
            });
        // The root consumes this sample only when opening. Movement over another line of
        // an already-open trigger must not reposition it or restart the opening timer.
        self.0.inline_point.set(sample);
    }
    fn record_inline_point(&self, id: ElementId, point: (f32, f32)) {
        if self.0.kind.get() == PopupKind::HoverCard {
            let state = self.0.state.borrow();
            if !state.open.get_val() || state.trigger.get_val() != Some(id) {
                self.sample_inline_point(id, point);
            }
        }
    }
    fn request_hover_open(
        &self,
        id: ElementId,
        entry_point: Option<(f32, f32)>,
    ) -> anyhow::Result<()> {
        if self.0.kind.get() == PopupKind::HoverCard
            && self
                .0
                .inline_point
                .get()
                .is_none_or(|(owner, _)| owner != id)
            && let Some(point) = entry_point
        {
            // A focus event can clear the sample while the hover opening is still pending.
            // Preview Card's delayed hover proposal falls back to the original entry event.
            self.sample_inline_point(id, point);
        }
        self.request(true, DialogChangeReason::TriggerHover, Some(id), None, None)?;
        Ok(())
    }

    fn track_touch_hover(&self, trigger: Option<ElementId>) {
        // Base PreviewCard accepts mouse-like motion (including pen). Windows can send the
        // touch-promoted hover through the same hit path. Remember that target so the
        // shared move fallback cannot turn it into a mouse entry without leaving it.
        let mut h = self.0.hover.borrow_mut();
        h.over_touch_trigger = trigger;
        h.over_trigger = None;
        if h.pending.is_some_and(|task| task.kind == TaskKind::Open) {
            h.cancel_timer();
        }
        drop(h);
        self.update_hover_listener();
    }

    pub(super) fn hover_enter(
        &self,
        id: ElementId,
        pointer: WindowPointer<'_>,
    ) -> anyhow::Result<()> {
        let Some((_, options)) = self.hover_entry(id) else {
            return Ok(());
        };
        if self.touch_hover(pointer) {
            self.track_touch_hover(Some(id));
            return Ok(());
        }
        self.record_inline_point(id, pointer.position);
        {
            let mut h = self.0.hover.borrow_mut();
            h.cancel_timer();
            h.corridor = None;
            h.over_touch_trigger = None;
            h.over_trigger = Some(id);
            h.over_popup = false;
            h.entry_point = Some(pointer.position);
            h.last_point = Some((pointer.position.0.into(), pointer.position.1.into()));
            h.blocked = false;
        }
        let open = self.state().open.get_val();
        let other = self.state().trigger.get_val() != Some(id);
        let reenter = matches!(self.0.lifecycle.phase.get(), DialogStatus::Exiting)
            && self.0.lifecycle.reason.get_val() == DialogChangeReason::TriggerHover;
        if (open && other) || (!open && (reenter || options.delay.is_zero())) {
            self.request_hover_open(id, Some(pointer.position))?;
        }
        if self.0.kind.get() == PopupKind::HoverCard
            && !open
            && !options.delay.is_zero()
            && !reenter
        {
            // PreviewCard uses entry delay, not restMs: actual motion inside its link
            // must not postpone the original opening deadline.
            self.arm_hover(TaskKind::Open, id, options.delay)?;
        }
        self.update_hover_listener();
        Ok(())
    }
    pub(super) fn hover_leave(
        &self,
        id: ElementId,
        pointer: WindowPointer<'_>,
    ) -> anyhow::Result<()> {
        if self.touch_hover(pointer) {
            self.track_touch_hover(self.hover_trigger_at(pointer));
            return Ok(());
        }
        let left = {
            let mut h = self.0.hover.borrow_mut();
            if h.over_touch_trigger == Some(id) {
                h.over_touch_trigger = None;
            }
            let left = h.over_trigger == Some(id);
            if left {
                h.over_trigger = None;
            }
            if h.pending
                .is_some_and(|task| task.kind == TaskKind::Open && task.id == id)
            {
                h.cancel_timer();
            }
            left
        };
        // Tooltip's mouseleave belongs to its registered trigger, not the popup's mount.
        // Closing clears active popup ownership but must not suppress the source's repeated
        // close proposal when the pointer later leaves that still-hovered native trigger.
        if self.0.kind.get().passive() && !self.effective_open() && left {
            // The source close delay still applies after an unaccepted controlled/vetoed
            // open. Notify only at that deadline, and allow a later real press to cancel it.
            if let Some((_, options)) = self.hover_entry(id) {
                if options.close_delay.is_zero() {
                    self.request(false, DialogChangeReason::TriggerHover, None, None, None)?;
                } else {
                    self.arm_hover(TaskKind::Close, id, options.close_delay)?;
                }
            }
        } else if self.can_hover_close()
            && self.state().trigger.get_val() == Some(id)
            && self.hover_trigger_at(pointer).is_none()
        {
            if self.0.kind.get() == PopupKind::Tooltip && !self.0.passive.hoverable.get() {
                self.queue_hover_close()?;
            } else if self
                .0
                .lifecycle
                .popup
                .get()
                .is_some_and(|popup| pointer.is_within(popup))
            {
                let mut h = self.0.hover.borrow_mut();
                h.over_popup = true;
                h.corridor = None;
                h.cancel_timer();
            } else if let Some(placement) = { self.0.hover.borrow().placement } {
                let origin = (pointer.position.0.into(), pointer.position.1.into());
                self.0.hover.borrow_mut().corridor = Some(Corridor::new(origin, placement.side));
                self.sample_corridor(pointer, true)?;
            }
        }
        self.update_hover_listener();
        Ok(())
    }
    fn hover_move(&self, pointer: WindowPointer<'_>) -> anyhow::Result<()> {
        let trigger = self.hover_trigger_at(pointer);
        if self.touch_hover(pointer) {
            self.track_touch_hover(trigger);
            return Ok(());
        }
        if let Some(id) = trigger {
            if self.0.hover.borrow().over_touch_trigger == Some(id) {
                return Ok(());
            }
            if self.0.hover.borrow().over_trigger != Some(id) {
                self.hover_enter(id, pointer)?;
            } else {
                self.record_inline_point(id, pointer.position);
            }
            let Some((_, options)) = self.hover_entry(id) else {
                return Ok(());
            };
            let mut h = self.0.hover.borrow_mut();
            let point: (f64, f64) = (pointer.position.0.into(), pointer.position.1.into());
            let jitter = h.pending.is_some_and(|task| task.kind == TaskKind::Open)
                && h.last_point.is_some_and(|last: (f64, f64)| {
                    (point.0 - last.0).powi(2) + (point.1 - last.1).powi(2) < 2.0
                });
            h.last_point = Some(point);
            let rest = !h.blocked
                && !jitter
                && (!self.state().open.get_val() || self.state().trigger.get_val() != Some(id));
            drop(h);
            if rest && self.0.kind.get() != PopupKind::HoverCard && !options.delay.is_zero() {
                self.arm_hover(TaskKind::Open, id, options.delay)?;
            }
        } else if self.can_hover_close() {
            let over = self
                .0
                .lifecycle
                .popup
                .get()
                .is_some_and(|popup| pointer.is_within(popup));
            if over {
                let mut h = self.0.hover.borrow_mut();
                h.over_trigger = None;
                h.over_popup = true;
                h.corridor = None;
                h.cancel_timer();
            } else if self.0.hover.borrow().corridor.is_some() {
                self.sample_corridor(pointer, false)?;
            }
        }
        self.update_hover_listener();
        Ok(())
    }
    fn sample_corridor(&self, pointer: WindowPointer<'_>, leave: bool) -> anyhow::Result<()> {
        let Some(id) = self.state().trigger.get_val() else {
            return Ok(());
        };
        let Some(anchor) = self
            .0
            .triggers
            .borrow()
            .get(&id)
            .and_then(|entry| entry.geometry.as_ref().and_then(StateCell::get_val))
        else {
            return Ok(());
        };
        let mut h = self.0.hover.borrow_mut();
        if h.pending
            .is_some_and(|task| task.kind == TaskKind::Corridor)
        {
            h.cancel_timer();
        }
        let Some(popup) = h.popup else { return Ok(()) };
        let over_popup = self
            .0
            .lifecycle
            .popup
            .get()
            .is_some_and(|id| pointer.is_within(id));
        let Some(corridor) = &mut h.corridor else {
            return Ok(());
        };
        let outcome = corridor.sample(
            anchor,
            popup,
            Sample {
                point: (pointer.position.0.into(), pointer.position.1.into()),
                time: clock_millis(),
                leave,
                over_reference: leave || pointer.is_within(id),
                over_popup: !leave && over_popup,
                related_popup: leave && over_popup,
            },
        );
        drop(h);
        match outcome {
            Outcome::Keep => {}
            Outcome::Wait => self.arm_hover(TaskKind::Corridor, id, Duration::from_millis(40))?,
            Outcome::Close => self.queue_hover_close()?,
        }
        Ok(())
    }
}
fn clock_millis() -> f64 {
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests;
