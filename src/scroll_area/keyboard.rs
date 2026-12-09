//! The viewport owns keyboard destinations. Motion owns time, easing and velocity.
use super::{
    ScrollAreaContext, ScrollAreaSnapshot, WHEEL_PIXELS,
    geometry::round_scroll_offset,
    model::Model,
    scroll_timing::{SCROLL_EPSILON, keyframes, retarget_timing},
};
use crate::direction::Direction;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::component_event::ScrollNavigation,
    motion::{MotionPolicy, binding::NumberMotion},
};
use std::{cell::Cell, rc::Weak, time::Duration};

const KEYBOARD_TIME: Duration = Duration::from_millis(150);

#[derive(Clone, Copy)]
struct Segment {
    origin: [f64; 2],
    current: [f64; 2],
    target: [f64; 2],
    generation: u64,
}

impl Segment {
    fn dominant_delta(self) -> f64 {
        dominant([
            self.target[0] - self.origin[0],
            self.target[1] - self.origin[1],
        ])
    }
}

pub(super) struct KeyboardScroll {
    track: NumberMotion,
    segment: Cell<Option<Segment>>,
    generation: Cell<u64>,
    sampled_generation: Cell<u64>,
    sampled_displacement: Cell<f64>,
    animated: Cell<bool>,
}

impl KeyboardScroll {
    pub fn new(ctx: &mut BuildContext, owner: ElementId, model: Weak<Model>) -> Self {
        let errors = ctx.error_reporter();
        let completion = model.clone();
        let (id, track) = ctx
            .motion_manager
            .binding(owner, Duration::ZERO)
            .property(keyframes(0., 1.), move |progress| {
                if let Some(model) = model.upgrade() {
                    let context = ScrollAreaContext(model);
                    if let Some(keyboard) = context.0.keyboard.get() {
                        match keyboard.apply(&context, f64::from(progress)) {
                            Ok(()) => errors.clear(),
                            Err(error) => errors.report(error),
                        }
                    }
                }
            })
            .on_complete(move || {
                if let Some(model) = completion.upgrade()
                    && let Some(keyboard) = model.keyboard.get()
                    && keyboard.segment.get().is_some_and(|segment| {
                        segment.generation == keyboard.sampled_generation.get()
                    })
                {
                    keyboard.segment.set(None);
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
            animated: Cell::new(true),
        }
    }

    pub fn press(
        &self,
        context: &ScrollAreaContext,
        navigation: ScrollNavigation,
    ) -> anyhow::Result<bool> {
        let snapshot = context.snapshot()?;
        let previous = self.segment.get();
        let offset = to_point(snapshot.offset);
        let current = previous.map_or(offset, |segment| segment.current);
        let base = clamp(previous.map_or(offset, |segment| segment.target), snapshot);
        let Some(target) = destination(snapshot, base, navigation) else {
            return Ok(false);
        };
        if target == base {
            return Ok(previous.is_some());
        }
        context.0.activity.input()?;
        let displacement = dominant([target[0] - current[0], target[1] - current[1]]);
        if !self.animated.get() || displacement.abs() < SCROLL_EPSILON {
            self.cancel();
            context.set_keyboard_offset(target[0] as f32, target[1] as f32)?;
            return Ok(true);
        }
        // Several keys can queue in one frame. The installed track's velocity still belongs
        // to the sampled segment until Motion consumes the replacement.
        let velocity = if previous.is_some() {
            self.sampled_displacement.get() * self.track.velocity().unwrap_or(0.)
        } else {
            0.
        };
        let (duration, easing) = retarget_timing(KEYBOARD_TIME, displacement, velocity);
        anyhow::ensure!(
            self.track
                .animate(easing, duration, Duration::ZERO, keyframes(0., 1.)),
            "Scroll Area keyboard motion has retired"
        );
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.segment.set(Some(Segment {
            origin: current,
            current,
            target,
            generation,
        }));
        context.0.request_redraw();
        Ok(true)
    }

    fn apply(&self, context: &ScrollAreaContext, progress: f64) -> anyhow::Result<()> {
        let Some(mut segment) = self.segment.get() else {
            return Ok(());
        };
        let snapshot = context.snapshot()?;
        segment.current = std::array::from_fn(|axis| {
            segment.origin[axis] + (segment.target[axis] - segment.origin[axis]) * progress
        });
        self.sampled_generation.set(segment.generation);
        self.sampled_displacement.set(segment.dominant_delta());
        self.segment.set(Some(segment));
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
        context.set_keyboard_offset(position[0] as f32, position[1] as f32)?;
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
            context.set_keyboard_offset(segment.target[0] as f32, segment.target[1] as f32)?;
        }
        Ok(())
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
        ScrollNavigation::PageDown => [x, y + page()],
        ScrollNavigation::PageUp => [x, y - page()],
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
            let input = scroll.keyboard();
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
            let input = scroll.keyboard();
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
}
