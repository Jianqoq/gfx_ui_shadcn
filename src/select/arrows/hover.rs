use crate::select::scroll::{Inner, Scroll};
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    ids::ElementId,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
    time::Duration,
};

const STEP_INTERVAL: Duration = Duration::from_millis(40);

#[derive(Default)]
pub(super) struct Hover {
    scroll: RefCell<Weak<Inner>>,
    timer: OnceCell<FrameCallbackTrigger>,
    armed: Cell<bool>,
    pub height: Cell<f64>,
}

impl Hover {
    pub fn new<const UP: bool>(ctx: &mut BuildContext, id: ElementId) -> anyhow::Result<Rc<Self>> {
        let hover = Rc::new(Self::default());
        let weak = Rc::downgrade(&hover);
        let timer = ctx.frame_callback(id, move || {
            let Some(hover) = weak.upgrade() else {
                return Ok(());
            };
            let step = match hover.current() {
                Some(scroll) if hover.armed.get() => scroll.step(UP, hover.height.get()),
                _ => Ok(false),
            };
            if matches!(step, Ok(true)) && hover.armed.get() {
                hover.timer().request_after(STEP_INTERVAL);
            } else {
                hover.stop();
            }
            step.map(|_| ())
        })?;
        let _ = hover.timer.set(timer);
        Ok(hover)
    }

    fn timer(&self) -> &FrameCallbackTrigger {
        self.timer.get().expect("scroll arrow timer is registered")
    }

    fn current(&self) -> Option<Scroll> {
        self.scroll.borrow().upgrade().map(Scroll)
    }

    pub fn bind(&self, scroll: &Scroll) {
        self.scroll.replace(Rc::downgrade(&scroll.0));
    }

    pub fn retire(&self) {
        self.stop();
        self.scroll.replace(Weak::new());
    }

    pub fn stop(&self) {
        self.timer().cancel();
        self.armed.set(false);
    }

    pub fn arm(&self) {
        if let Some(scroll) = self.current().filter(Scroll::is_open)
            && !self.armed.replace(true)
        {
            scroll.clear_active();
            if self.armed.get() {
                self.timer().request_after(STEP_INTERVAL);
            }
        }
    }
}
