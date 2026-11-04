//! Source scroll activity, with independent axis deadlines and no continuously scheduled frames.
use super::ScrollOrientation;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger, Widget},
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

const SCROLL_TIMEOUT: Duration = Duration::from_millis(500);
const SCROLL_END: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollActivity {
    /// The pointer is within the root, including its content and rails.
    pub hovering: bool,
    pub scrolling_x: bool,
    pub scrolling_y: bool,
}
#[derive(Default)]
struct Clock {
    state: ScrollActivity,
    user: bool,
    previous: (f32, f32),
    restore: Option<Instant>,
    axes: [Option<Instant>; 2],
}
impl Clock {
    fn expire(&mut self, now: Instant) {
        if self.restore.is_some_and(|d| d <= now) {
            self.restore = None;
            self.user = false;
        }
        for i in 0..2 {
            if self.axes[i].is_some_and(|d| d <= now) {
                self.axes[i] = None;
                self.set_axis(i, false);
            }
        }
    }
    fn next(&self) -> Option<Instant> {
        self.axes.into_iter().chain([self.restore]).flatten().min()
    }
    fn set_axis(&mut self, i: usize, value: bool) {
        if i == 0 {
            self.state.scrolling_x = value;
        } else {
            self.state.scrolling_y = value;
        }
    }
    fn start_axis(&mut self, i: usize, now: Instant) {
        self.set_axis(i, true);
        self.axes[i] = Some(now + SCROLL_TIMEOUT);
    }
    fn direct_scroll(&mut self, position: (f32, f32), now: Instant) {
        if position.0 != self.previous.0 {
            self.start_axis(0, now);
        }
        if position.1 != self.previous.1 {
            self.start_axis(1, now);
        }
        self.previous = position;
    }
    fn scroll_event(&mut self, position: (f32, f32), now: Instant) {
        if self.user {
            self.direct_scroll(position, now);
        }
        // Source restores programmatic modality after 100ms without an actual scroll event.
        self.restore = Some(now + SCROLL_END);
    }
}
pub(super) struct Activity {
    pub state: StateCell<ScrollActivity>,
    clock: RefCell<Clock>,
    timer: RefCell<Option<FrameCallbackTrigger>>,
    scheduled: Cell<Option<Instant>>,
    alive: Cell<bool>,
    redraw: Rc<Cell<bool>>,
}
impl Activity {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Rc<Self>> {
        let value = Rc::new(Self {
            state: StateCell::default(),
            clock: RefCell::default(),
            timer: RefCell::default(),
            scheduled: Cell::new(None),
            alive: Cell::new(true),
            redraw: root.get_base().get_redraw_signal(),
        });
        let weak = Rc::downgrade(&value);
        let timer = ctx.frame_callback(root.id(), move || {
            if let Some(value) = weak.upgrade() {
                value.scheduled.set(None);
                value.change(|_, _| {})?;
            }
            Ok(())
        })?;
        value.timer.replace(Some(timer));
        let weak = Rc::downgrade(&value);
        ctx.on_unmount(root.id(), move |_| {
            if let Some(value) = weak.upgrade() {
                value.alive.set(false);
                value.scheduled.set(None);
                if let Some(timer) = value.timer.borrow_mut().take() {
                    timer.cancel();
                }
            }
            Ok(())
        })?;
        Ok(value)
    }
    fn change(&self, change: impl FnOnce(&mut Clock, Instant)) -> anyhow::Result<()> {
        anyhow::ensure!(self.alive.get(), "Scroll activity has retired");
        let now = Instant::now();
        let (state, next) = {
            let mut clock = self.clock.borrow_mut();
            clock.expire(now);
            change(&mut clock, now);
            (clock.state, clock.next())
        };
        if self.scheduled.get() != next {
            let timer = self.timer.borrow();
            let timer = timer
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Scroll activity timer has retired"))?;
            if let Some(deadline) = next {
                anyhow::ensure!(
                    timer.request_after(deadline.saturating_duration_since(Instant::now())),
                    "Scroll activity timer has retired"
                );
            } else {
                timer.cancel();
            }
            self.scheduled.set(next);
        }
        // Reserve before publishing: a synchronous observer may cancel or replace this deadline.
        // Publishing first would overwrite that newer decision with this call's stale reservation.
        if self.state.get_val() != state {
            self.state.set(state);
            self.redraw.set(true);
        }
        Ok(())
    }
    pub fn input(&self) -> anyhow::Result<()> {
        self.change(|c, _| c.user = true)
    }
    pub fn hover(&self, value: bool) -> anyhow::Result<()> {
        self.change(|c, _| c.state.hovering = value)
    }
    pub fn scroll_event(&self, position: (f32, f32)) -> anyhow::Result<()> {
        self.change(|c, now| c.scroll_event(position, now))
    }
    pub fn direct_scroll(&self, position: (f32, f32)) -> anyhow::Result<()> {
        self.change(|c, now| c.direct_scroll(position, now))
    }
    pub fn drag(&self, axis: ScrollOrientation) -> anyhow::Result<()> {
        self.change(|c, now| c.start_axis(usize::from(axis == ScrollOrientation::Vertical), now))
    }
    pub fn end_drag(&self, axis: ScrollOrientation) -> anyhow::Result<()> {
        self.change(|c, _| {
            let i = usize::from(axis == ScrollOrientation::Vertical);
            c.set_axis(i, false);
            c.axes[i] = None;
        })
    }
}
#[cfg(test)]
mod tests;
