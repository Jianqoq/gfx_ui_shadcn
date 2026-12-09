use super::*;
use crate::scroll_area::ScrollArea;
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

fn move_single(pan: &mut Pan, position: Vec2, time: Option<Duration>) -> Option<Movement> {
    pan.update(
        position,
        time,
        &[TouchPoint {
            id: 1,
            origin: (0., 0.),
            previous_position: (pan.previous.x as f32, pan.previous.y as f32),
            position: (position.x as f32, position.y as f32),
        }],
        Some(1),
    )
}

#[test]
fn rebasing_the_centroid_preserves_the_scroll_owner() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = registry
            .touch_route(viewport, [viewport].into_iter())
            .unwrap();
        let time = |ms| Some(Duration::from_millis(ms));
        let mut pan = Pan::new(Vec2::ZERO, route, time(1), &[], None);
        assert!(move_single(&mut pan, Vec2::new(0., -10.), time(11)).is_none());
        let first = move_single(&mut pan, Vec2::new(0., -40.), time(41)).unwrap();
        assert!(first.claim);
        assert_eq!(first.scroll.unwrap().1, (0., 25.));
        context.scroll_to(0., 25.).unwrap();
        pan.previous = Vec2::new(20., -60.);
        assert_eq!(context.snapshot().unwrap().offset, (0., 25.));
        let next = move_single(&mut pan, Vec2::new(20., -108.), time(65)).unwrap();
        assert!(!next.claim);
        let (owner, offset) = next.scroll.unwrap();
        assert!(Rc::ptr_eq(&owner.0, &context.0));
        assert_eq!(offset, (0., 73.));
    });
}

#[test]
fn first_scroll_averages_individual_slop_corrections_and_keeps_the_fraction() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = registry
            .touch_route(viewport, [viewport].into_iter())
            .unwrap();
        let mut pan = Pan::new(Vec2::ZERO, route, None, &[], None);
        assert!(move_single(&mut pan, Vec2::new(0., -10.), None).is_none());
        pan.previous = Vec2::new(14., -10.);
        let points = |first_y| {
            [
                TouchPoint {
                    id: 1,
                    origin: (0., 0.),
                    previous_position: (0., -10.),
                    position: (0., first_y),
                },
                TouchPoint {
                    id: 2,
                    origin: (28., -10.),
                    previous_position: (28., -10.),
                    position: (28., -10.),
                },
            ]
        };
        assert!(
            pan.update(Vec2::new(14., -12.5), None, &points(-15.), Some(1))
                .is_none()
        );
        let first = pan
            .update(Vec2::new(14., -15.), None, &points(-20.), Some(1))
            .unwrap();
        assert!(first.claim);
        assert_eq!(first.scroll.unwrap().1, (0., 3.));
        context.scroll_to(0., 3.).unwrap();
        let next = pan
            .update(Vec2::new(14., -18.), None, &points(-26.), Some(1))
            .unwrap();
        assert!(!next.claim);
        assert_eq!(next.scroll.unwrap().1, (0., 6.));
    });
}

#[test]
fn first_scroll_uses_the_reported_point_and_applies_bounds_to_the_frame_delta() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = || {
            registry
                .touch_route(viewport, [viewport].into_iter())
                .unwrap()
        };
        // ID order and notification order are independent.
        for (reported, start, first_y, second_y, expected) in [
            (42, 0., -40., 10., 8.),
            (3, 0., -40., 10., 13.),
            (42, 100., -40., 40., 93.),
            (42, 10., 40., -40., 18.),
        ] {
            context.scroll_to(0., start).unwrap();
            let mut pan = Pan::new(Vec2::new(14., 0.), route(), None, &[], None);
            let points = [
                TouchPoint {
                    id: 3,
                    origin: (28., 0.),
                    previous_position: (28., 0.),
                    position: (28., second_y),
                },
                TouchPoint {
                    id: 42,
                    origin: (0., 0.),
                    previous_position: (0., 0.),
                    position: (0., first_y),
                },
            ];
            let position = Vec2::new(14., f64::from(first_y + second_y) * 0.5);
            let step = pan.update(position, None, &points, Some(reported)).unwrap();
            assert!(step.claim);
            assert_eq!(step.scroll.unwrap().1, (0., expected));
        }
    });
}

#[test]
fn vertical_lock_applies_before_the_first_delta_of_a_two_contact_frame() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        context.scroll_to(50., 100.).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = registry
            .touch_route(viewport, [viewport].into_iter())
            .unwrap();
        let down = [
            TouchPoint {
                id: 3,
                origin: (130., 113.),
                previous_position: (130., 113.),
                position: (130., 113.),
            },
            TouchPoint {
                id: 42,
                origin: (70., 113.),
                previous_position: (70., 113.),
                position: (70., 113.),
            },
        ];
        let mut pan = Pan::new(Vec2::new(100., 113.), route, None, &down, Some(42));
        let moved = [
            TouchPoint {
                position: (145., 91.),
                ..down[0]
            },
            TouchPoint {
                position: (55., 91.),
                ..down[1]
            },
        ];
        let step = pan
            .update(Vec2::new(100., 91.), None, &moved, Some(42))
            .unwrap();
        assert!(step.claim);
        assert_eq!(step.scroll.unwrap().1, (50., 116.));
    });
}

#[test]
fn three_contacts_start_from_the_raw_centroid_step() {
    let points = [0., 14., 28.].map(|x| TouchPoint {
        id: x as u32,
        origin: (x, 0.),
        previous_position: (x, 0.),
        position: (x, -4.),
    });
    let position = Vec2::new(14., -4.);
    let raw = Vec2::new(0., 4.);
    assert_eq!(
        initial_scroll(&points, Some(0), position, raw),
        Some((raw, position))
    );
}

#[test]
fn a_contact_lifting_before_scroll_retires_the_pending_gesture() {
    let points = [
        TouchPoint {
            id: 1,
            origin: (0., 0.),
            previous_position: (0., 0.),
            position: (0., -8.),
        },
        TouchPoint {
            id: 2,
            origin: (28., -12.),
            previous_position: (28., -12.),
            position: (28., -22.),
        },
    ];
    for remaining in [&points[..1], &points[1..]] {
        let pan = Pan::new(Vec2::new(14., -15.), Vec::new(), None, &points, None);
        assert!(pan.pending_contact_lifted(remaining));
    }
    let mut pan = Pan::new(Vec2::ZERO, Vec::new(), None, &points[..1], None);
    assert!(!pan.pending_contact_lifted(&points));
    assert!(
        pan.change_contacts(Vec2::new(14., -15.), None, &points, Some(2), &[], false)
            .is_none()
    );
    assert!(pan.pending_contact_lifted(&points[1..]));
}

#[test]
fn existing_fingers_keep_their_centroid_when_another_finger_joins() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let centroid = |points: &[TouchPoint]| {
            points
                .iter()
                .map(|point| Vec2::new(f64::from(point.position.0), f64::from(point.position.1)))
                .sum::<Vec2>()
                / points.len() as f64
        };
        let down = [1, 2, 3, 4].map(|id| {
            let position = (id as f32 * 30., 0.);
            TouchPoint {
                id,
                origin: position,
                previous_position: position,
                position,
            }
        });
        let panning = down.map(|point| TouchPoint {
            position: (point.position.0, -24.),
            ..point
        });
        for (old_count, move_first, join_first) in [(2, 33., 27.), (3, 40., 36.)] {
            for reported in 1..=old_count as u32 + 1 {
                context.scroll_to(0., 0.).unwrap();
                let original = &down[..old_count];
                let route = registry
                    .touch_route(viewport, [viewport].into_iter())
                    .unwrap();
                let mut pan = Pan::new(centroid(original), route, None, original, Some(1));
                let before_join = &panning[..old_count];
                let first = pan
                    .update(centroid(before_join), None, before_join, Some(1))
                    .unwrap();
                assert!(first.claim);
                let (_, (_, before)) = first.scroll.unwrap();
                context.scroll_to(0., before).unwrap();

                let mut joined = panning;
                for point in &mut joined[..old_count] {
                    point.previous_position = point.position;
                    point.position.1 -= 16.;
                }
                let added = &mut joined[old_count];
                added.origin = added.position;
                added.previous_position = added.position;
                let frame = &joined[..=old_count];
                let movement = pan
                    .change_contacts(centroid(frame), None, frame, Some(reported), &[], false)
                    .unwrap();
                assert!(!movement.claim);
                let expected = if reported as usize <= old_count {
                    move_first
                } else {
                    join_first
                };
                assert_eq!(
                    movement.scroll.unwrap().1,
                    (0., expected),
                    "{old_count} existing fingers, first notification {reported}"
                );
            }
        }
    });
}

#[test]
fn movement_before_a_lift_uses_the_previous_contact_count() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        context.scroll_to(0., 100.).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let old = [1, 2, 3, 4].map(|id| TouchPoint {
            id,
            origin: (id as f32 * 30., 0.),
            previous_position: (id as f32 * 30., -24.),
            position: (id as f32 * 30., -40.),
        });
        for (count, reported, peer_delta, expected) in [
            (3, 1, -16., 111.),
            (4, 1, -16., 108.),
            (3, 1, 16., 100.),
            (3, 3, -16., 116.),
        ] {
            let route = registry
                .touch_route(viewport, [viewport].into_iter())
                .unwrap();
            let centroid_x = |count| 15. * f64::from(count + 1);
            let mut pan = Pan::new(
                Vec2::new(centroid_x(count), -40.),
                route,
                None,
                &old[..count as usize],
                Some(1),
            );
            pan.start_scrolling(Vec2::new(0., 16.));
            let mut points = old;
            for (point, delta) in points.iter_mut().zip([-16., peer_delta, 0.]) {
                point.previous_position = point.position;
                point.position.1 += delta;
            }
            let position = Vec2::new(
                centroid_x(count - 1),
                -40. + f64::from(peer_delta - 16.) / f64::from(count - 1),
            );
            let result = pan.change_contacts(
                position,
                None,
                &points[..count as usize - 1],
                Some(reported),
                &[count as u32],
                false,
            );
            let offset = result
                .and_then(|movement| movement.scroll.map(|(_, offset)| offset))
                .unwrap_or((0., 100.));
            assert_eq!(
                offset,
                (0., expected),
                "{count} contacts, report {reported}"
            );
        }
    });
}

#[test]
fn moving_contact_uses_the_count_at_its_notification_when_contacts_change() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = || {
            registry
                .touch_route(viewport, [viewport].into_iter())
                .unwrap()
        };
        let primary = |before, after| TouchPoint {
            id: 1,
            origin: (0., 0.),
            previous_position: (0., before),
            position: (0., after),
        };
        let added = TouchPoint {
            id: 2,
            origin: (28., -40.),
            previous_position: (28., -40.),
            position: (28., -40.),
        };
        // The same physical movement contributes either 16 or 8 px, depending on
        // whether its notification came before or after the second finger joined.
        for (reported, expected_join) in [(1, 41.), (2, 33.)] {
            context.scroll_to(0., 0.).unwrap();
            let mut pan = Pan::new(Vec2::ZERO, route(), None, &[primary(0., 0.)], None);
            let first = move_single(&mut pan, Vec2::new(0., -40.), None).unwrap();
            assert_eq!(first.scroll.unwrap().1, (0., 25.));
            context.scroll_to(0., 25.).unwrap();
            let join = pan
                .change_contacts(
                    Vec2::new(14., -48.),
                    None,
                    &[primary(-40., -56.), added],
                    Some(reported),
                    &[],
                    false,
                )
                .unwrap();
            assert!(!join.claim);
            assert_eq!(join.scroll.unwrap().1, (0., expected_join));
            context.scroll_to(0., expected_join).unwrap();

            let lift = pan
                .change_contacts(
                    Vec2::new(0., -72.),
                    None,
                    &[primary(-56., -72.)],
                    Some(reported),
                    &[],
                    false,
                )
                .unwrap();
            assert!(!lift.claim);
            assert_eq!(lift.scroll.unwrap().1, (0., 49.));
        }
    });
}

#[test]
fn crossing_slop_before_the_other_contact_lifts_starts_the_pan() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = || {
            registry
                .touch_route(viewport, [viewport].into_iter())
                .unwrap()
        };
        let points = [
            TouchPoint {
                id: 1,
                origin: (0., 0.),
                previous_position: (0., 0.),
                position: (0., 0.),
            },
            TouchPoint {
                id: 2,
                origin: (28., 0.),
                previous_position: (28., 0.),
                position: (28., 0.),
            },
        ];
        let survivor = [TouchPoint {
            position: (0., -40.),
            ..points[0]
        }];
        let position = Vec2::new(0., -40.);
        let mut pan = Pan::new(Vec2::new(14., 0.), route(), None, &points, None);
        let move_first = pan
            .change_contacts(position, None, &survivor, Some(1), &[], true)
            .unwrap();
        assert!(move_first.claim);
        assert_eq!(move_first.scroll.unwrap().1, (0., 13.));
        context.scroll_to(0., 13.).unwrap();
        let next = move_single(&mut pan, Vec2::new(0., -56.), None).unwrap();
        assert!(!next.claim);
        assert_eq!(next.scroll.unwrap().1, (0., 29.));

        let mut pan = Pan::new(Vec2::new(14., 0.), route(), None, &points, None);
        assert!(
            pan.change_contacts(position, None, &survivor, Some(2), &[], true)
                .is_none()
        );
        assert!(!pan.recognized);
    });
}

#[test]
fn one_pan_claims_after_slop_and_keeps_the_inner_owner_at_its_edge() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<ScrollArea<Rect>>::build(ctx).unwrap();
        let outer = area.context();
        let outer_id = area.inner.viewport.id();
        let inner_area = area.content_mut();
        let inner = inner_area.context();
        let inner_id = inner_area.inner.viewport.id();
        outer.measure((238., 158.), (360., 520.)).unwrap();
        inner.measure((138., 102.), (300., 360.)).unwrap();
        outer.scroll_to(60., 200.).unwrap();
        inner.scroll_to(50., 240.).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let route = || {
            registry
                .touch_route(inner_id, [inner_id, outer_id].into_iter())
                .unwrap()
        };

        assert!(
            registry
                .touch_route(outer_id, [inner_id, outer_id].into_iter())
                .is_none()
        );
        let mut drag = Pan::new(Vec2::ZERO, route(), None, &[], None);
        assert!(move_single(&mut drag, Vec2::new(0., -15.), None).is_none());
        let first = move_single(&mut drag, Vec2::new(0., -21.), None).unwrap();
        assert!(first.claim);
        let (target, offset) = first.scroll.unwrap();
        assert!(Rc::ptr_eq(&target.0, &inner.0));
        assert_eq!(offset, (50., 246.));
        target.scroll_to(offset.0, offset.1).unwrap();
        let next = move_single(&mut drag, Vec2::new(0., -64.), None).unwrap();
        assert!(!next.claim);
        let (target, offset) = next.scroll.unwrap();
        assert!(Rc::ptr_eq(&target.0, &inner.0));
        assert_eq!(offset, (50., 258.));
        target.scroll_to(offset.0, offset.1).unwrap();

        let mut next_drag = Pan::new(Vec2::ZERO, route(), None, &[], None);
        let (target, offset) = move_single(&mut next_drag, Vec2::new(0., -64.), None)
            .unwrap()
            .scroll
            .unwrap();
        assert!(Rc::ptr_eq(&target.0, &outer.0));
        assert_eq!(offset, (60., 249.));
    });
}

#[test]
fn diagonal_slop_and_fractional_rtl_offsets_preserve_motion_on_the_intended_axes() {
    let mut rail = Rail::Pending;
    rail.observe(Vec2::new(22., 2.));
    assert_eq!(rail.constrain(Vec2::new(7., 0.7)), Vec2::new(7., 0.));
    rail.observe(Vec2::new(84., 9.));
    assert_eq!(rail.constrain(Vec2::new(62., 7.)), Vec2::new(62., 0.));
    let mut free = Rail::Pending;
    let delta = Vec2::new(3., 4.);
    free.observe(Vec2::new(27., 28.));
    assert_eq!(free.constrain(delta), delta);
    let snapshot = ScrollAreaSnapshot {
        viewport: (200., 100.),
        content: (500., 500.),
        offset: (40., 50.25),
        direction: Direction::Rtl,
    };
    let first = DragPosition::after(snapshot, None, Vec2::new(-9.5, 0.));
    assert_eq!(first.raw, [49.5, 50.25]);
    assert_eq!(first.presented, (49., 50.25));
    let held = ScrollAreaSnapshot {
        offset: first.presented,
        ..snapshot
    };
    let next = DragPosition::after(held, Some(first), Vec2::new(-0.5, 0.));
    assert_eq!(next.raw, [50., 50.25]);
    assert_eq!(next.presented, (50., 50.25));
}

#[test]
fn release_velocity_uses_each_pointer_notification_in_a_frame() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let time = |ms| Some(Duration::from_millis(ms));
        let leading = TouchPoint {
            id: 1,
            origin: (0., 0.),
            previous_position: (0., 0.),
            position: (0., 0.),
        };
        let trailing = TouchPoint {
            id: 2,
            origin: (28., -32.),
            previous_position: (28., -32.),
            position: (28., -32.),
        };

        for (reported, expected_velocity) in [(1, 677.2727272727), (2, 600.)] {
            context.scroll_to(0., 0.).unwrap();
            let route = registry
                .touch_route(viewport, [viewport].into_iter())
                .unwrap();
            let mut pan = Pan::new(Vec2::ZERO, route, time(0), &[leading], Some(1));
            let first = move_single(&mut pan, Vec2::new(0., -32.), time(20)).unwrap();
            assert!(first.claim);
            let (_, (x, y)) = first.scroll.unwrap();
            context.scroll_to(x, y).unwrap();

            let mut points = [
                TouchPoint {
                    previous_position: (0., -32.),
                    position: (0., -32.),
                    ..leading
                },
                trailing,
            ];
            assert!(
                pan.change_contacts(Vec2::new(14., -32.), time(40), &points, Some(2), &[], false)
                    .is_none()
            );
            for frame in 1..=5 {
                for (point, distance) in points.iter_mut().zip([4., 12.]) {
                    point.previous_position = point.position;
                    point.position.1 -= distance;
                }
                let center = Vec2::new(14., -32. - 8. * frame as f64);
                let movement = pan
                    .update(center, time(40 + 20 * frame), &points, Some(reported))
                    .unwrap();
                let (_, (x, y)) = movement.scroll.unwrap();
                context.scroll_to(x, y).unwrap();
            }
            assert_eq!(context.snapshot().unwrap().offset, (0., 57.));
            let Release {
                velocity: [x, velocity],
                ..
            } = pan.release(time(160), &[1, 2]).unwrap();
            assert_eq!(x, 0.);
            assert!(
                (velocity - expected_velocity).abs() < 1e-6,
                "first notification {reported}: {velocity} != {expected_velocity}"
            );
        }
    });
}

#[test]
fn fling_preserves_the_fractional_drag_position() {
    with_build_context(|ctx| {
        let area = ScrollArea::<Rect>::build(ctx).unwrap();
        let viewport = area.inner.viewport.id();
        let owner = area.inner.root.id();
        let context = area.context();
        context.measure((160., 160.), (360., 520.)).unwrap();
        let registry = ScrollViewports::window(ctx).upgrade().unwrap();
        let time = |ms| Some(Duration::from_millis(ms));
        let point = |y| TouchPoint {
            id: 1,
            origin: (0., 0.),
            previous_position: (0., y),
            position: (0., y),
        };

        for (drag, override_y, settled) in [
            (38.5, None, 107.),
            (39., None, 108.),
            (38.5, Some(44.), 113.),
        ] {
            context.scroll_to(0., 0.).unwrap();
            let route = registry
                .touch_route(viewport, [viewport].into_iter())
                .unwrap();
            let mut pan = Pan::new(Vec2::ZERO, route, time(0), &[point(0.)], Some(1));
            let held = move_single(&mut pan, Vec2::new(0., -15. - drag), time(20)).unwrap();
            assert!(held.claim);
            let (_, (x, y)) = held.scroll.unwrap();
            context.scroll_to(x, y).unwrap();
            assert_eq!(context.snapshot().unwrap().offset.1, 39.);
            if let Some(y) = override_y {
                context.scroll_to(0., y).unwrap();
            }
            // Keep the velocity identical even though the held positions differ.
            pan.velocity.record(time(80), [point(-12.08)]);
            pan.velocity.record(time(100), [point(-24.16)]);
            let Release {
                context,
                origin,
                velocity,
            } = pan.release(time(120), &[1]).unwrap();
            assert!((velocity[1] - 604.).abs() < 1e-3);
            registry
                .start_touch_fling(&context, origin, velocity, None)
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            ctx.motion_manager
                .seek_component_animations(&owner, Duration::from_millis(260))
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            ctx.motion_manager
                .seek_component_animations(&owner, Duration::from_secs(1))
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(context.snapshot().unwrap().offset.1, settled);
        }
    });
}

#[test]
fn stationary_contacts_do_not_add_movement_notifications() {
    let initial = [1, 2, 3].map(|id| {
        let position = (id as f32 * 28., 0.);
        TouchPoint {
            id,
            origin: position,
            previous_position: position,
            position,
        }
    });
    for (first_step, expected) in [(0., -451.5151515152), (-4., -459.6491228070)] {
        let mut velocity = ContactVelocity::default();
        velocity.record(Some(Duration::ZERO), initial);
        let mut points = initial;
        for frame in 1..=5 {
            for (point, step) in points.iter_mut().zip([first_step, -8., -12.]) {
                point.previous_position = point.position;
                point.position.1 += step;
            }
            velocity.record_moves(Some(Duration::from_millis(20 * frame)), &points, Some(3));
        }
        let rate = velocity
            .release(Some(Duration::from_millis(120)), &[1, 3, 2])
            .unwrap();
        assert!(
            (rate.y - expected).abs() < 1e-6,
            "first contact step {first_step}: {rate:?}"
        );
    }
}

#[test]
fn release_uses_the_last_contact_velocity_in_the_reported_release_order() {
    let (velocity, time, _) = release_trace(-8., -16.);
    let forward = velocity.release(time, &[7, 3]).unwrap();
    let reverse = velocity.release(time, &[3, 7]).unwrap();
    assert!((forward.y + 800.).abs() < 1e-6);
    assert!((reverse.y + 400.).abs() < 1e-6);

    let (stationary, time, _) = release_trace(-10., 0.);
    assert_eq!(stationary.release(time, &[7, 3]), Some(Vec2::ZERO));
    let (opposed, time, _) = release_trace(-8., 4.);
    assert!(opposed.release(time, &[7, 3]).is_none());
    assert!(opposed.release(time, &[3, 7]).is_none());
    assert!(
        velocity
            .release(Some(Duration::from_millis(250)), &[7, 3])
            .is_none()
    );
}

#[test]
fn release_opposition_uses_every_movement_delivered_before_the_lift() {
    let sample = |index: f32| {
        [
            (1, 0., index, 0.),
            (2, 30., 30., 0.),
            (3, 60., 60., -8. * index),
        ]
        .map(|(id, x, new_x, y)| TouchPoint {
            id,
            origin: (x, 0.),
            previous_position: (x, 0.),
            position: (new_x, y),
        })
    };
    for moves_before_change in [true, false] {
        let mut velocity = ContactVelocity::default();
        for index in 0..6 {
            velocity.record(
                Some(Duration::from_millis(20 * index)),
                sample(index as f32),
            );
        }
        let prior = sample(5.);
        let moved = [(6., 0.), (30., 24.)];
        let [left, right] = [prior[0], prior[1]].map(|point| TouchPoint {
            previous_position: point.position,
            position: moved[(point.id - 1) as usize],
            ..point
        });
        velocity.change_contacts(
            Some(Duration::from_millis(120)),
            &prior,
            &[left, right],
            if moves_before_change {
                Some(1)
            } else {
                Some(3)
            },
            moves_before_change,
            &[3],
        );
        assert_eq!(
            velocity
                .release(Some(Duration::from_millis(140)), &[1, 2])
                .is_none(),
            moves_before_change,
            "movement before lift {moves_before_change}"
        );
    }
}

#[test]
fn lifting_one_finger_preserves_the_survivor_unless_their_velocities_oppose() {
    let (mut velocity, release, points) = release_trace(-8., -16.);
    let survivor = TouchPoint {
        previous_position: points[0].position,
        ..points[0]
    };
    velocity.change_contacts(release, &points, &[survivor], Some(3), false, &[3]);
    let time = release.map(|time| time + Duration::from_millis(20));
    assert!((velocity.release(time, &[7]).unwrap().y + 400.).abs() < 1e-6);

    let (mut opposed, release, points) = release_trace(-8., 4.);
    opposed.change_contacts(release, &points, &[survivor], Some(3), false, &[3]);
    assert!(opposed.release(time, &[7]).is_none());
    for i in 1..=3 {
        let point = TouchPoint {
            position: (0., survivor.position.1 - i as f32 * 8.),
            ..survivor
        };
        opposed.record(
            release.map(|time| time + Duration::from_millis(i * 20)),
            [point],
        );
    }
    let time = release.map(|time| time + Duration::from_millis(80));
    assert!((opposed.release(time, &[7]).unwrap().y + 400.).abs() < 1e-6);
}

fn release_trace(
    first_step: f32,
    last_step: f32,
) -> (ContactVelocity, Option<Duration>, [TouchPoint; 2]) {
    let mut velocity = ContactVelocity::default();
    let points = |index: f32| {
        [(7, 0., first_step), (3, 20., last_step)].map(|(id, x, step)| TouchPoint {
            id,
            origin: (x, 0.),
            previous_position: (x, step * (index - 1.).max(0.)),
            position: (x, step * index),
        })
    };
    for i in 0..=5 {
        velocity.record(Some(Duration::from_millis(i * 20)), points(i as f32));
    }
    (velocity, Some(Duration::from_millis(120)), points(5.))
}
