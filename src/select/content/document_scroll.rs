use gfx_ui::{build::BuildContext, ids::ElementId};

const TOUCH_GUTTER: f32 = 20.;

pub(super) enum Mode {
    Unlocked,
    Locked,
    Touch { measurement: Option<(f32, f32)> },
}

#[derive(Default)]
pub(super) struct Lock {
    registered: bool,
    touch_decision: Option<bool>,
}

impl Lock {
    #[cfg(test)]
    pub(super) fn is_registered(&self) -> bool {
        self.registered
    }

    pub fn sync(
        &mut self,
        ctx: &mut BuildContext,
        owner: ElementId,
        mode: Mode,
    ) -> gfx_ui::errors::Result<()> {
        let locked = self.decide(mode);
        if self.registered != locked {
            ctx.set_document_scroll_lock(owner, locked)?;
            self.registered = locked;
        }
        Ok(())
    }

    fn decide(&mut self, mode: Mode) -> bool {
        match mode {
            Mode::Touch { measurement } => {
                if self.touch_decision.is_none()
                    && let Some((popup, viewport)) = measurement
                {
                    // Base samples offsetWidth when the touch Positioner becomes active. Its
                    // later anchor-width publication and viewport changes do not rerun the effect.
                    let (popup, viewport) = (popup.round(), viewport.round());
                    self.touch_decision =
                        Some(viewport > 0. && popup > 0. && popup >= viewport - TOUCH_GUTTER);
                }
                self.touch_decision.unwrap_or(false)
            }
            Mode::Unlocked | Mode::Locked => {
                self.touch_decision = None;
                matches!(mode, Mode::Locked)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_lock_samples_width_once_per_enabled_opening() {
        let mut lock = Lock::default();
        let touch = |popup, viewport| Mode::Touch {
            measurement: Some((popup, viewport)),
        };
        assert!(!lock.decide(Mode::Touch { measurement: None }));
        assert!(!lock.decide(touch(144., 760.)));
        assert!(
            !lock.decide(touch(740., 760.)),
            "an anchor width published after mount does not relock"
        );
        assert!(!lock.decide(Mode::Unlocked));
        assert!(
            lock.decide(touch(740., 760.)),
            "20 logical pixels of gutter counts as wide"
        );
        assert!(
            lock.decide(touch(740., 800.)),
            "resize keeps the decision while touch lock remains enabled"
        );
        assert!(!lock.decide(Mode::Unlocked));
        assert!(
            !lock.decide(touch(739., 760.)),
            "21 logical pixels leaves room to swipe outside"
        );
        assert!(lock.decide(Mode::Locked));
        assert!(!lock.decide(Mode::Unlocked));
    }
}
