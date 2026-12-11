//! A viewport shares one Motion binding between keyboard scrolling and touch inertia.
use super::{
    ScrollAreaContext, ScrollAreaSnapshot, WHEEL_PIXELS,
    fling::Fling,
    geometry::round_scroll_offset,
    model::Model,
    scroll_timing::{SCROLL_EPSILON, keyframes, retarget_timing},
};
use crate::direction::Direction;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::component_event::ScrollNavigation,
    motion::{Ease, MotionPolicy, binding::NumberMotion},
};
use std::{cell::Cell, rc::Weak, time::Duration};

const KEYBOARD_TIME: Duration = Duration::from_millis(150);
const MIN_FLING_DELTA: f64 = 0.1;

#[derive(Clone, Copy)]
struct Segment {
    kind: SegmentKind,
    origin: [f64; 2],
    current: [f64; 2],
    target: [f64; 2],
    last_progress: f64,
    generation: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SegmentKind {
    Keyboard,
    Fling,
}

impl Segment {
    fn displacement(self) -> [f64; 2] {
        std::array::from_fn(|axis| self.target[axis] - self.origin[axis])
    }

    fn sample(&mut self, progress: f64) -> bool {
        let travel = self.displacement();
        if self.kind == SegmentKind::Keyboard {
            self.current = std::array::from_fn(|axis| self.origin[axis] + travel[axis] * progress);
            return true;
        }
        let step = progress - self.last_progress;
        if step <= 0. {
            return false;
        }
        self.last_progress = progress;
        let delta = travel.map(|distance| distance * step);
        // Chromium advances the curve before filtering subpixel updates.
        // The expiration sample ends the fling without moving the viewport.
        if progress >= 1. || dominant(delta).abs() <= MIN_FLING_DELTA {
            return false;
        }
        self.current = std::array::from_fn(|axis| self.current[axis] + delta[axis]);
        true
    }
}

pub(super) struct ViewportMotion {
    track: NumberMotion,
    segment: Cell<Option<Segment>>,
    generation: Cell<u64>,
    sampled_generation: Cell<u64>,
    sampled_displacement: Cell<f64>,
    sampled_kind: Cell<SegmentKind>,
    animated: Cell<bool>,
}

impl ViewportMotion {
    pub fn new(ctx: &mut BuildContext, owner: ElementId, model: Weak<Model>) -> Self {
        let errors = ctx.error_reporter();
        let completion = model.clone();
        let (id, track) = ctx
            .motion_manager
            .binding(owner, Duration::ZERO)
            .property(keyframes(0., 1.), move |progress| {
                if let Some(model) = model.upgrade() {
                    let context = ScrollAreaContext(model);
                    if let Some(motion) = context.0.viewport_motion.get() {
                        match motion.apply(&context, f64::from(progress)) {
                            Ok(()) => errors.clear(),
                            Err(error) => errors.report(error),
                        }
                    }
                }
            })
            .on_complete(move || {
                if let Some(model) = completion.upgrade()
                    && let Some(motion) = model.viewport_motion.get()
                    && motion.segment.get().is_some_and(|segment| {
                        segment.generation == motion.sampled_generation.get()
                    })
                {
                    motion.segment.set(None);
                }
            })
            .build_with_velocity_trigger();
        ctx.motion_manager.pause_animation(id);
        Self {
            track,
            segment: Cell::new(None),
            generation: Cell::new(0),
            sampled_generation: Cell::new(0),
            sampled_displacement: Cell::new(0.),
            sampled_kind: Cell::new(SegmentKind::Keyboard),
            animated: Cell::new(true),
        }
    }

    pub fn press(
        &self,
        context: &ScrollAreaContext,
        navigation: ScrollNavigation,
    ) -> anyhow::Result<bool> {
        let snapshot = context.snapshot()?;
        let previous = self
            .segment
            .get()
            .filter(|s| s.kind == SegmentKind::Keyboard);
        let offset = to_point(snapshot.offset);
        let current = previous.map_or(offset, |segment| segment.current);
        let base = clamp(previous.map_or(offset, |segment| segment.target), snapshot);
        let Some(target) = destination(snapshot, base, navigation) else {
            return Ok(false);
        };
        if target == base {
            return Ok(previous.is_some() || self.cancel_fling());
        }
        context.0.activity.input()?;
        let displacement = dominant([target[0] - current[0], target[1] - current[1]]);
        if !self.animated.get() || displacement.abs() < SCROLL_EPSILON {
            self.cancel();
            context.set_motion_offset(target[0] as f32, target[1] as f32)?;
            return Ok(true);
        }
        // Several keys can queue in one frame. The installed track's velocity still belongs
        // to the sampled segment until Motion consumes the replacement.
        let velocity = if previous.is_some() && self.sampled_kind.get() == SegmentKind::Keyboard {
            self.sampled_displacement.get() * self.track.velocity().unwrap_or(0.)
        } else {
            0.
        };
        let (duration, easing) = retarget_timing(KEYBOARD_TIME, displacement, velocity);
        self.start(
            context,
            SegmentKind::Keyboard,
            current,
            target,
            duration,
            easing,
        )?;
        Ok(true)
    }

    pub fn fling(
        &self,
        context: &ScrollAreaContext,
        origin: [f64; 2],
        velocity: [f64; 2],
        window: Option<(f32, f32)>,
    ) -> anyhow::Result<bool> {
        if !self.animated.get() {
            return Ok(false);
        }
        let snapshot = context.snapshot()?;
        let Some(fling) = Fling::from_velocity(velocity, window.unwrap_or(snapshot.viewport))
        else {
            return Ok(false);
        };
        let origin = clamp(origin, snapshot);
        let target = std::array::from_fn(|i| origin[i] + fling.distance[i]);
        if clamp(target, snapshot) == origin {
            return Ok(false);
        }
        context.0.activity.input()?;
        self.start(
            context,
            SegmentKind::Fling,
            origin,
            target,
            fling.duration,
            fling.easing,
        )?;
        Ok(true)
    }

    fn start(
        &self,
        context: &ScrollAreaContext,
        kind: SegmentKind,
        origin: [f64; 2],
        target: [f64; 2],
        duration: Duration,
        easing: Ease,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.track
                .animate(easing, duration, Duration::ZERO, keyframes(0., 1.)),
            "Scroll Area viewport motion has retired"
        );
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.segment.set(Some(Segment {
            kind,
            origin,
            current: origin,
            target,
            last_progress: 0.,
            generation,
        }));
        context.0.request_redraw();
        Ok(())
    }

    fn apply(&self, context: &ScrollAreaContext, progress: f64) -> anyhow::Result<()> {
        let Some(mut segment) = self.segment.get() else {
            return Ok(());
        };
        let snapshot = context.snapshot()?;
        let moved = segment.sample(progress);
        self.sampled_generation.set(segment.generation);
        self.sampled_displacement
            .set(dominant(segment.displacement()));
        self.sampled_kind.set(segment.kind);
        self.segment.set(Some(segment));
        if !moved {
            return Ok(());
        }
        let offset = to_point(snapshot.offset);
        let mut position = clamp(segment.current, snapshot);
        for axis in 0..2 {
            position[axis] = if segment.origin[axis] == segment.target[axis] {
                offset[axis]
            } else {
                let sign = if axis == 0 && snapshot.direction == Direction::Rtl {
                    -1.
                } else {
                    1.
                };
                round_scroll_offset(position[axis] * sign) * sign
            };
        }
        context.set_motion_offset(position[0] as f32, position[1] as f32)?;
        // Clip the sampled position, not the destination. Rescaling the destination changes
        // speed as a short viewport approaches an edge, and can incorrectly hand off to a parent.
        let maximum = to_point(snapshot.maximum());
        if segment.kind == SegmentKind::Fling
            && (0..2).all(|i| {
                let delta = segment.target[i] - segment.origin[i];
                delta == 0.
                    || delta.is_sign_positive() && segment.current[i] >= maximum[i]
                    || delta.is_sign_negative() && segment.current[i] <= 0.
            })
            && self
                .segment
                .get()
                .is_some_and(|active| active.generation == segment.generation)
        {
            self.cancel();
        }
        Ok(())
    }

    /// An immediate CSS scroll assignment translates the in-flight curve without restarting it.
    pub fn adjust(&self, before: (f32, f32), after: (f32, f32)) {
        if let Some(mut segment) = self.segment.get() {
            let before = to_point(before);
            let after = to_point(after);
            for axis in 0..2 {
                let change = round_scroll_offset(after[axis]) - round_scroll_offset(before[axis]);
                segment.origin[axis] += change;
                segment.target[axis] += change;
                segment.current[axis] += change;
            }
            self.segment.set(Some(segment));
        }
    }

    pub fn set_policy(
        &self,
        context: &ScrollAreaContext,
        policy: MotionPolicy,
    ) -> anyhow::Result<()> {
        let animated = policy.duration().is_some();
        self.animated.set(animated);
        if !animated && let Some(segment) = self.segment.get() {
            self.cancel();
            if segment.kind == SegmentKind::Keyboard {
                context.set_motion_offset(segment.target[0] as f32, segment.target[1] as f32)?;
            }
        }
        Ok(())
    }

    pub fn keyboard_active(&self) -> bool {
        self.segment
            .get()
            .is_some_and(|s| s.kind == SegmentKind::Keyboard)
    }

    pub fn fling_active(&self) -> bool {
        self.segment
            .get()
            .is_some_and(|s| s.kind == SegmentKind::Fling)
    }

    pub fn cancel_fling(&self) -> bool {
        let active = self.fling_active();
        if active {
            self.cancel();
        }
        active
    }

    pub fn cancel(&self) {
        if self.segment.take().is_some() {
            self.sampled_displacement.set(0.);
            self.track.cancel();
        }
    }
}

fn to_point((x, y): (f32, f32)) -> [f64; 2] {
    [f64::from(x), f64::from(y)]
}

fn dominant([x, y]: [f64; 2]) -> f64 {
    if x.abs() > y.abs() { x } else { y }
}

fn clamp([x, y]: [f64; 2], snapshot: ScrollAreaSnapshot) -> [f64; 2] {
    let [max_x, max_y] = to_point(snapshot.maximum());
    [x.clamp(0., max_x), y.clamp(0., max_y)]
}

fn destination(
    snapshot: ScrollAreaSnapshot,
    [x, y]: [f64; 2],
    navigation: ScrollNavigation,
) -> Option<[f64; 2]> {
    let sign = if snapshot.direction == Direction::Rtl {
        -1.
    } else {
        1.
    };
    let line = f64::from(WHEEL_PIXELS);
    let page = || {
        (f64::from(snapshot.viewport.1.round()) * 0.875)
            .floor()
            .max(1.)
    };
    let next = match navigation {
        ScrollNavigation::Down => [x, y + line],
        ScrollNavigation::Up => [x, y - line],
        ScrollNavigation::Right => [x + sign * line, y],
        ScrollNavigation::Left => [x - sign * line, y],
        ScrollNavigation::PageDown | ScrollNavigation::SpacePageDown => [x, y + page()],
        ScrollNavigation::PageUp | ScrollNavigation::SpacePageUp => [x, y - page()],
        ScrollNavigation::Home => [x, 0.],
        ScrollNavigation::End => [x, f64::from(snapshot.maximum().1)],
        _ => return None,
    };
    Some(clamp(next, snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{scroll_area::ScrollArea, theme::Theme};
    use gfx_ui::{
        build::Widget, elements::Rect, layout::StyleExt, prelude::*, testing::with_build_context,
    };

    fn seek(ctx: &mut BuildContext, owner: ElementId, millis: u64) {
        ctx.motion_manager.update_animations().unwrap();
        ctx.motion_manager
            .seek_component_animations(&owner, Duration::from_millis(millis))
            .unwrap();
        ctx.motion_manager.update_animations().unwrap();
    }

    fn fling_down(scroll: &ScrollAreaContext) {
        scroll
            .viewport_motion()
            .fling(
                scroll,
                to_point(scroll.snapshot().unwrap().offset),
                [0., 1000.],
                Some((540., 320.)),
            )
            .unwrap();
    }

    #[test]
    fn queued_keys_use_the_destination_and_a_reverse_preserves_velocity() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            area.width(px(238.)).height(px(158.));
            area.content_mut().width(px(360.)).height(px(520.));
            area.configure(ctx, &Theme::default(), Default::default())
                .unwrap();
            crate::test_frames::idle(area.as_mut(), ctx, (238., 158.)).unwrap();
            let scroll = area.context();
            let owner = area.inner.root.id();
            let input = scroll.viewport_motion();
            let y = || scroll.snapshot().unwrap().offset.1;
            scroll.scroll_to(50., 100.).unwrap();
            for _ in 0..2 {
                assert!(input.press(&scroll, ScrollNavigation::Down).unwrap());
            }
            assert_eq!(y(), 100.);
            // Reverse before reaching the first 40 px boundary. At the exact midpoint
            // the first Up has already reached its target and correctly stops the track.
            seek(ctx, owner, 60);
            assert!(
                (125. ..=129.).contains(&y()),
                "the accumulated step was {} at 60 ms",
                y()
            );
            let before = y();
            assert!(input.press(&scroll, ScrollNavigation::Up).unwrap());
            assert!(input.press(&scroll, ScrollNavigation::Up).unwrap());
            seek(ctx, owner, 20);
            assert!(y() > before, "reversal restarted with zero velocity");
            seek(ctx, owner, 150);
            assert_eq!(scroll.snapshot().unwrap().offset, (50., 100.));
            assert!(input.segment.get().is_none());
        });
    }

    #[test]
    fn direct_assignment_and_instant_policy_adjust_or_settle_the_same_track() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            let theme = Theme::default();
            area.width(px(238.)).height(px(158.));
            area.content_mut().width(px(360.)).height(px(520.));
            area.configure(ctx, &theme, Default::default()).unwrap();
            crate::test_frames::idle(area.as_mut(), ctx, (238., 158.)).unwrap();
            let scroll = area.context();
            let owner = area.inner.root.id();
            let input = scroll.viewport_motion();
            scroll.scroll_to(50., 100.).unwrap();
            input.press(&scroll, ScrollNavigation::End).unwrap();
            seek(ctx, owner, 60);
            let old_y = scroll.snapshot().unwrap().offset.1;
            assert!(old_y > 100. && old_y < 362.);
            scroll.scroll_to(20., 0.).unwrap();
            seek(ctx, owner, 150);
            assert_eq!(scroll.snapshot().unwrap().offset, (20., 362. - old_y));

            input.press(&scroll, ScrollNavigation::End).unwrap();
            theme.motion.set(MotionPolicy::Instant);
            assert_eq!(scroll.snapshot().unwrap().offset, (20., 362.));
            assert!(input.segment.get().is_none());
            assert!(!input.press(&scroll, ScrollNavigation::Down).unwrap());
            assert!(input.press(&scroll, ScrollNavigation::PageUp).unwrap());
            assert_eq!(scroll.snapshot().unwrap().offset, (20., 224.));
            seek(ctx, owner, 150);
            assert_eq!(scroll.snapshot().unwrap().offset, (20., 224.));
        });
    }

    #[test]
    fn touch_momentum_clips_at_the_edge_without_stretching_the_curve() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            area.width(px(238.)).height(px(158.));
            area.content_mut().width(px(360.)).height(px(520.));
            area.configure(ctx, &Theme::default(), Default::default())
                .unwrap();
            crate::test_frames::idle(area.as_mut(), ctx, (238., 158.)).unwrap();
            let scroll = area.context();
            let owner = area.inner.root.id();
            let motion = scroll.viewport_motion();
            scroll.scroll_to(30.25, 335.).unwrap();
            fling_down(&scroll);
            seek(ctx, owner, 45);
            assert_eq!(scroll.snapshot().unwrap().offset, (30.25, 362.));
            assert!(motion.segment.get().is_none());
            fling_down(&scroll);
            assert!(motion.segment.get().is_none());
        });
    }

    #[test]
    fn a_fling_does_not_publish_tiny_updates_or_its_completed_sample() {
        with_build_context(|ctx| {
            let area = ScrollArea::<Rect>::build(ctx).unwrap();
            let scroll = area.context();
            scroll.measure((240., 160.), (360., 520.)).unwrap();
            scroll.scroll_to(30.25, 57.).unwrap();
            let motion = scroll.viewport_motion();
            let velocity = [0., 451.5151515152];
            let window = (540., 320.);
            let distance = Fling::from_velocity(velocity, window).unwrap().distance[1];
            assert!(distance > 38.52 && distance < 38.6);

            for tiny_tail in [false, true] {
                scroll.scroll_to(30.25, 57.).unwrap();
                assert!(
                    motion
                        .fling(&scroll, [30.25, 57.], velocity, Some(window))
                        .unwrap()
                );
                motion.apply(&scroll, 38.49 / distance).unwrap();
                assert_eq!(scroll.snapshot().unwrap().offset, (30.25, 95.));
                if tiny_tail {
                    motion.apply(&scroll, 38.52 / distance).unwrap();
                    assert_eq!(scroll.snapshot().unwrap().offset, (30.25, 95.));
                }
                motion.apply(&scroll, 1.).unwrap();
                assert_eq!(scroll.snapshot().unwrap().offset, (30.25, 95.));
                motion.cancel();
            }

            scroll.scroll_to(30.25, 57.).unwrap();
            assert!(
                motion
                    .fling(&scroll, [30.25, 57.], velocity, Some(window))
                    .unwrap()
            );
            for sample in 1..=12 {
                motion
                    .apply(&scroll, f64::from(sample) * 0.09 / distance)
                    .unwrap();
            }
            assert_eq!(scroll.snapshot().unwrap().offset, (30.25, 57.));
            motion.apply(&scroll, 1.68 / distance).unwrap();
            assert_eq!(scroll.snapshot().unwrap().offset, (30.25, 58.));
        });
    }

    #[test]
    fn explicit_scroll_during_a_fling_translates_its_remaining_path_on_both_axes() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            area.width(px(238.)).height(px(158.));
            area.content_mut().width(px(360.)).height(px(520.));
            area.configure(ctx, &Theme::default(), Default::default())
                .unwrap();
            crate::test_frames::idle(area.as_mut(), ctx, (238., 158.)).unwrap();
            let scroll = area.context();
            let owner = area.inner.root.id();
            let input = scroll.viewport_motion();
            scroll.scroll_to(0., 85.).unwrap();
            fling_down(&scroll);
            seek(ctx, owner, 60);
            let (_, y) = scroll.snapshot().unwrap().offset;
            assert!(y > 85.);

            scroll.scroll_to(40., y - 40.).unwrap();
            assert!(input.fling_active());
            seek(ctx, owner, 430);
            seek(ctx, owner, 500);
            assert_eq!(scroll.snapshot().unwrap().offset, (40., 234.));
            assert!(!input.fling_active());
        });
    }

    #[test]
    fn keyboard_and_instant_policy_take_over_at_the_current_touch_position() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            let theme = Theme::default();
            area.width(px(238.)).height(px(158.));
            area.content_mut().width(px(360.)).height(px(520.));
            area.configure(ctx, &theme, Default::default()).unwrap();
            crate::test_frames::idle(area.as_mut(), ctx, (238., 158.)).unwrap();
            let scroll = area.context();
            let owner = area.inner.root.id();
            let motion = scroll.viewport_motion();
            scroll.scroll_to(30.25, 10.).unwrap();
            fling_down(&scroll);
            seek(ctx, owner, 60);
            let offset = scroll.snapshot().unwrap().offset;
            assert!((10. ..199.).contains(&offset.1));
            assert!(motion.press(&scroll, ScrollNavigation::Down).unwrap());
            seek(ctx, owner, 150);
            assert_eq!(scroll.snapshot().unwrap().offset, (30.25, offset.1 + 40.));

            fling_down(&scroll);
            seek(ctx, owner, 60);
            let offset = scroll.snapshot().unwrap().offset;
            theme.motion.set(MotionPolicy::Instant);
            seek(ctx, owner, 500);
            assert_eq!(scroll.snapshot().unwrap().offset, offset);
            assert!(motion.segment.get().is_none());
            fling_down(&scroll);
            assert!(motion.segment.get().is_none());
        });
    }
}
