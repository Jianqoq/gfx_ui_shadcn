//! The pinned Base gesture opens while a primary contact is still down.
use super::{Region, Regions};
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    input::{ModifiersState, MouseButton},
    interaction::{TouchContact, TouchPhase, WindowTouch, component_event::ActivationSource},
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    time::Duration,
};

const LONG_PRESS_DELAY: Duration = Duration::from_millis(500);
const MOVE_LIMIT: f32 = 10.0;
const TOUCH_ANCHOR_EXTENT: f64 = 10.0;

struct Press {
    point: (f32, f32),
    modifiers: ModifiersState,
    contact: TouchContact,
}

fn within_motion_limit(origin: (f32, f32), point: (f32, f32)) -> bool {
    (point.0 - origin.0).abs() <= MOVE_LIMIT && (point.1 - origin.1).abs() <= MOVE_LIMIT
}

pub(super) struct TouchHold {
    pending: RefCell<Option<Press>>,
    timer: FrameCallbackTrigger,
}
impl TouchHold {
    pub(super) fn register(
        ctx: &mut BuildContext,
        region: &Rc<Region>,
        index: Weak<Regions>,
    ) -> anyhow::Result<Self> {
        let weak = Rc::downgrade(region);
        let timer = ctx.frame_callback(region.id, move || {
            if let Some(region) = weak.upgrade() {
                region.touch().open(&region)?;
            }
            Ok(())
        })?;
        let weak = Rc::downgrade(region);
        ctx.touch_observer(region.id, move |event| {
            if let Some(region) = weak.upgrade() {
                region.touch().observe(&region, &index, event)?;
            }
            Ok(())
        })?
        .set_enabled(true);
        Ok(Self {
            pending: RefCell::new(None),
            timer,
        })
    }

    fn observe(
        &self,
        region: &Region,
        index: &Weak<Regions>,
        event: WindowTouch<'_>,
    ) -> anyhow::Result<()> {
        match event.phase {
            TouchPhase::Started
                if event.started_within(region.id)
                    && index
                        .upgrade()
                        .and_then(|regions| regions.nearest(|id| event.started_within(id)))
                        == Some(region.id) =>
            {
                anyhow::ensure!(
                    self.timer.request_after(LONG_PRESS_DELAY),
                    "context menu hold timer has retired"
                );
                self.pending.replace(Some(Press {
                    point: event.position,
                    modifiers: event.modifiers,
                    contact: event.contact(),
                }));
            }
            TouchPhase::Moved => {
                let moved = self
                    .pending
                    .borrow()
                    .as_ref()
                    .is_some_and(|press| !within_motion_limit(press.point, event.position));
                if moved {
                    self.cancel();
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.cancel(),
            _ => {}
        }
        Ok(())
    }

    pub(super) fn cancel(&self) {
        if self.pending.borrow_mut().take().is_some() {
            self.timer.cancel();
        }
    }

    fn open(&self, region: &Region) -> anyhow::Result<()> {
        let Some(press) = self.pending.borrow_mut().take() else {
            return Ok(());
        };
        if region.enabled() {
            let (x, y) = press.point;
            let accepted = region.open_at(
                press.point,
                TOUCH_ANCHOR_EXTENT,
                ActivationSource::Pointer {
                    x,
                    y,
                    button: MouseButton::Left,
                    modifiers: press.modifiers,
                },
            )?;
            if accepted {
                press.contact.claim();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_press_motion_is_measured_per_axis_from_the_original_point() {
        let origin = (43.0, 69.0);
        assert!(within_motion_limit(origin, (33.0, 79.0)));
        assert!(!within_motion_limit(origin, (32.99, 69.0)));
        assert!(!within_motion_limit(origin, (43.0, 79.01)));
        assert!(!within_motion_limit(origin, (f32::NAN, 69.0)));
    }
}
