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
            if let Some(hover) = weak.upgrade()
                && let Some(scroll) = hover.current()
                && scroll.step(UP, hover.height.get())?
                && hover.armed.get()
            {
                hover.timer().request_after(STEP_INTERVAL);
            }
            Ok(())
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
        if !self.armed.replace(true)
            && let Some(scroll) = self.current()
        {
            scroll.clear_active();
            if self.armed.get() {
                self.timer().request_after(STEP_INTERVAL);
            }
        }
    }
}
