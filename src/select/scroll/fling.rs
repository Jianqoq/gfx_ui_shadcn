use super::{Inner, Scroll};
use crate::scroll_geometry::fling::{Fling, step};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::binding::{NumberMotion, property::Keyframe},
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
    time::Duration,
};

#[derive(Clone, Copy)]
struct Run {
    distance: f64,
    previous: f64,
}

/// One owner-scoped Motion track for all flings on this popup.
pub(super) struct Playback {
    track: NumberMotion,
    run: Cell<Option<Run>>,
}

impl Playback {
    pub fn new(ctx: &mut BuildContext, owner: ElementId, scroll: Weak<Inner>) -> Rc<Self> {
        let reporter = ctx.error_reporter();
        Rc::new_cyclic(|playback: &Weak<Self>| {
            let playback = playback.clone();
            let (id, track) = ctx
                .motion_manager
                .binding(owner, Duration::ZERO)
                .property(progress_keyframes(), move |sample| {
                    if let (Some(playback), Some(scroll)) = (playback.upgrade(), scroll.upgrade()) {
                        match playback.sample(&Scroll(scroll), f64::from(sample)) {
                            Ok(()) => reporter.clear(),
                            Err(error) => reporter.report(error),
                        }
                    }
                })
                .build_with_trigger();
            ctx.motion_manager.pause_animation(id);
            Self {
                track,
                run: Cell::new(None),
            }
        })
    }

    pub fn start(&self, scroll: &Scroll, velocity: f64, window: (f32, f32)) -> anyhow::Result<()> {
        let Some(fling) = Fling::from_velocity([0., velocity], window) else {
            return Ok(());
        };
        let distance = fling.distance[1];
        if at_end(scroll, distance) {
            return Ok(());
        }
        anyhow::ensure!(
            self.track.animate(
                fling.easing,
                fling.duration,
                Duration::ZERO,
                progress_keyframes()
            ),
            "Select touch inertia track has retired"
        );
        self.run.set(Some(Run {
            distance,
            previous: 0.,
        }));
        Ok(())
    }

    pub fn stop(&self) -> bool {
        let active = self.run.take().is_some();
        if active {
            self.track.cancel();
        }
        active
    }

    pub fn active(&self) -> bool {
        self.run.get().is_some()
    }

    fn sample(&self, scroll: &Scroll, progress: f64) -> anyhow::Result<()> {
        let Some(mut run) = self.run.get() else {
            return Ok(());
        };
        if progress >= 1. {
            self.run.set(None);
            return Ok(());
        }
        let portion = step(run.distance, progress, &mut run.previous);
        self.run.set(Some(run));
        if let Some(portion) = portion {
            scroll.move_by(run.distance * portion)?;
            if at_end(scroll, run.distance) {
                self.stop();
            }
        }
        Ok(())
    }
}

fn at_end(scroll: &Scroll, distance: f64) -> bool {
    let offset = scroll.0.offset.get_val();
    if distance > 0. {
        offset >= scroll.range()
    } else {
        offset <= 0.
    }
}

fn progress_keyframes() -> [Keyframe; 2] {
    [
        Keyframe {
            time: 0.,
            value: 0_f32.into(),
        },
        Keyframe {
            time: 1.,
            value: 1_f32.into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::select::scroll::Row;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

    #[test]
    fn fling_clips_each_sample_and_cancels_at_the_edge_without_rescaling_the_curve() {
        with_build_context(|ctx| {
            let owner = Rect::build(ctx).unwrap();
            let scroll = Scroll::new(ctx, owner.id()).unwrap();
            scroll.0.open.set(true);
            scroll.metrics(1000., 200.);
            scroll.publish(750.);

            let window = (1000., 600.);
            let velocity = 1500.;
            let distance = Fling::from_velocity([0., velocity], window)
                .unwrap()
                .distance[1];
            scroll.start_fling(velocity, window).unwrap();
            scroll.0.fling.sample(&scroll, 0.05).unwrap();
            assert!((scroll.0.offset.get_val() - (750. + distance * 0.05)).abs() < 0.001);
            assert!(scroll.flinging());
            scroll.0.fling.sample(&scroll, 0.30).unwrap();
            assert_eq!(scroll.0.offset.get_val(), 800.);
            assert!(!scroll.flinging());
            scroll.start_fling(velocity, window).unwrap();
            assert!(!scroll.flinging());
        });
    }

    #[test]
    fn keyboard_reveal_stops_fling_even_when_the_row_does_not_need_to_move() {
        with_build_context(|ctx| {
            let owner = Rect::build(ctx).unwrap();
            let item = Rect::build(ctx).unwrap();
            let scroll = Scroll::new(ctx, owner.id()).unwrap();
            scroll.0.open.set(true);
            scroll.metrics(1000., 200.);
            scroll.publish(100.);
            scroll.0.rows.borrow_mut().push(Row {
                id: item.id(),
                top: 160.,
                height: 28.,
            });

            scroll.start_fling(1200., (1000., 600.)).unwrap();
            assert!(scroll.flinging());
            assert_eq!(scroll.reveal(item.id()).unwrap(), 0.);
            assert!(!scroll.flinging());
            scroll.0.fling.sample(&scroll, 0.3).unwrap();
            assert_eq!(scroll.0.offset.get_val(), 100.);
        });
    }
}
