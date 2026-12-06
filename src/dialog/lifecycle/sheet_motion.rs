use crate::motion::{STANDARD, Track};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::{
        MotionPolicy,
        binding::{NumberMotion, property::Keyframe},
    },
    var::{StateCell, batch},
};
use std::{rc::Rc, time::Duration};

const PANEL: Duration = Duration::from_millis(200);
const BACKDROP: Duration = Duration::from_millis(150);

fn progress_keyframes() -> [Keyframe; 2] {
    [
        Keyframe {
            time: 0.0,
            value: 0.0.into(),
        },
        Keyframe {
            time: 1.0,
            value: 1.0.into(),
        },
    ]
}

fn drive(track: &NumberMotion, duration: Option<Duration>) {
    match duration {
        Some(duration) => track.animate(STANDARD, duration, Duration::ZERO, progress_keyframes()),
        None => track.cancel(),
    };
}

/// Sheet uses independently reversible CSS transitions on the panel and backdrop.
/// Both bindings advance on the window's native Motion clock.
pub(super) struct SheetMotion {
    panel: Track<f32>,
    backdrop: Rc<Track<f32>>,
    backdrop_motion: NumberMotion,
}

impl SheetMotion {
    pub fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        panel: StateCell<f32>,
        backdrop: StateCell<f32>,
    ) -> Self {
        let backdrop = Rc::new(Track::for_value(backdrop));
        let frame = backdrop.clone();
        let (id, backdrop_motion) = ctx
            .motion_manager
            .binding(owner, BACKDROP)
            .property(progress_keyframes(), move |progress| frame.sample(progress))
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        Self {
            panel: Track::for_value(panel),
            backdrop,
            backdrop_motion,
        }
    }

    pub fn sample_panel(&self, progress: f32) {
        self.panel.sample(progress);
    }

    /// Only the panel's completion decides popup lifetime. The backdrop can outlast it on an exit.
    pub fn transition(
        &self,
        panel_motion: Option<&NumberMotion>,
        target: f32,
        instant: bool,
    ) -> bool {
        let policy = |duration| {
            if instant {
                MotionPolicy::Instant
            } else {
                MotionPolicy::Animated(duration)
            }
        };
        let (panel, backdrop) = batch(|| {
            (
                self.panel.retarget(target, policy(PANEL)),
                self.backdrop.retarget(target, policy(BACKDROP)),
            )
        });
        drive(&self.backdrop_motion, backdrop);
        if let Some(motion) = panel_motion {
            drive(motion, panel);
        }
        panel.is_none()
    }

    pub fn cancel_backdrop(&self) {
        self.backdrop_motion.cancel();
    }

    pub fn reset(&self, panel: f32, backdrop: f32) {
        self.cancel_backdrop();
        batch(|| {
            self.panel.retarget(panel, MotionPolicy::Instant);
            self.backdrop.retarget(backdrop, MotionPolicy::Instant);
        });
    }
}
