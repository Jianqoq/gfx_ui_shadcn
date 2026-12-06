use crate::motion::{STANDARD, Track, Value};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::{
        MotionPolicy,
        binding::{NumberMotion, property::Keyframe},
    },
    var::{StateCell, batch},
};
use std::{cell::Cell, rc::Rc, time::Duration};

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

fn bind<T: Value>(
    ctx: &mut BuildContext,
    owner: ElementId,
    duration: Duration,
    output: StateCell<T>,
    on_complete: impl Fn() + 'static,
) -> (Rc<Track<T>>, NumberMotion) {
    let track = Rc::new(Track::for_value(output));
    let frame = track.clone();
    let (id, motion) = ctx
        .motion_manager
        .binding(owner, duration)
        .property(progress_keyframes(), move |progress| frame.sample(progress))
        .on_complete(on_complete)
        .build_with_trigger();
    ctx.motion_manager.pause_animation(id);
    (track, motion)
}

#[derive(Clone, Copy)]
pub(super) enum PanelTrack {
    Opacity,
    Translation,
}

fn policy(duration: Duration, instant: bool) -> MotionPolicy {
    if instant {
        MotionPolicy::Instant
    } else {
        MotionPolicy::Animated(duration)
    }
}

/// Sheet animates three CSS properties on the window's native Motion clock.
/// Opacity and translation jointly own panel completion; the backdrop has its own duration.
pub(super) struct SheetMotion {
    opacity: Track<f32>,
    backdrop: Rc<Track<f32>>,
    translation: Rc<Track<(f32, f32)>>,
    backdrop_motion: NumberMotion,
    translation_motion: NumberMotion,
    opacity_done: Cell<bool>,
    translation_done: Cell<bool>,
}

impl SheetMotion {
    pub fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        opacity: StateCell<f32>,
        backdrop: StateCell<f32>,
        translation: StateCell<(f32, f32)>,
        on_translated: impl Fn() + 'static,
    ) -> Self {
        let (backdrop, backdrop_motion) = bind(ctx, owner, BACKDROP, backdrop, || {});
        let (translation, translation_motion) = bind(ctx, owner, PANEL, translation, on_translated);
        Self {
            opacity: Track::for_value(opacity),
            backdrop,
            translation,
            backdrop_motion,
            translation_motion,
            opacity_done: Cell::new(true),
            translation_done: Cell::new(true),
        }
    }

    pub fn sample_panel(&self, progress: f32) {
        self.opacity.sample(progress);
    }

    pub fn transition(
        &self,
        panel_motion: Option<&NumberMotion>,
        target: f32,
        offset: (f32, f32),
        instant: bool,
    ) -> bool {
        let (opacity, backdrop, translation) = batch(|| {
            (
                self.opacity.retarget(target, policy(PANEL, instant)),
                self.backdrop.retarget(target, policy(BACKDROP, instant)),
                self.translation.retarget(offset, policy(PANEL, instant)),
            )
        });
        self.opacity_done.set(opacity.is_none());
        self.translation_done.set(translation.is_none());
        drive(&self.backdrop_motion, backdrop);
        drive(&self.translation_motion, translation);
        if let Some(motion) = panel_motion {
            drive(motion, opacity);
        }
        self.panel_done()
    }

    pub fn retarget_exit_translation(&self, offset: (f32, f32), instant: bool) -> Option<bool> {
        if self.translation.target() == offset {
            return None;
        }
        let duration = self.translation.retarget(offset, policy(PANEL, instant));
        self.translation_done.set(duration.is_none());
        drive(&self.translation_motion, duration);
        Some(self.panel_done())
    }

    pub fn complete(&self, track: PanelTrack) -> bool {
        match track {
            PanelTrack::Opacity => self.opacity_done.set(true),
            PanelTrack::Translation => self.translation_done.set(true),
        }
        self.panel_done()
    }

    fn panel_done(&self) -> bool {
        self.opacity_done.get() && self.translation_done.get()
    }

    pub fn cancel_auxiliary(&self) {
        self.backdrop_motion.cancel();
        self.translation_motion.cancel();
    }

    pub fn reset(&self, panel: f32, backdrop: f32, translation: (f32, f32)) {
        self.cancel_auxiliary();
        self.opacity_done.set(true);
        self.translation_done.set(true);
        batch(|| {
            self.opacity.retarget(panel, MotionPolicy::Instant);
            self.backdrop.retarget(backdrop, MotionPolicy::Instant);
            self.translation
                .retarget(translation, MotionPolicy::Instant);
        });
    }
}
