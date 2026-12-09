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
            position: (position.x as f32, position.y as f32),
        }],
    )
}

#[test]
fn changing_contacts_preserves_the_scroll_owner_and_clears_centroid_velocity() {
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
        let mut pan = Pan::new(Vec2::ZERO, route, time(1), &[]);
        assert!(move_single(&mut pan, Vec2::new(0., -10.), time(11)).is_none());
        let first = move_single(&mut pan, Vec2::new(0., -40.), time(41)).unwrap();
        assert!(first.claim);
        assert_eq!(first.scroll.unwrap().1, (0., 25.));
        context.scroll_to(0., 25.).unwrap();
        pan.rebase(Vec2::new(20., -60.), time(45));
        assert_eq!(context.snapshot().unwrap().offset, (0., 25.));
        let next = move_single(&mut pan, Vec2::new(20., -108.), time(65)).unwrap();
        assert!(!next.claim);
        let (owner, offset) = next.scroll.unwrap();
        assert!(Rc::ptr_eq(&owner.0, &context.0));
        assert_eq!(offset, (0., 73.));
        pan.rebase(Vec2::new(0., -108.), time(70));
        assert!(pan.release(time(75)).is_none());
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
        let mut pan = Pan::new(Vec2::ZERO, route, None, &[]);
        assert!(move_single(&mut pan, Vec2::new(0., -10.), None).is_none());
        pan.rebase(Vec2::new(14., -10.), None);
        let points = |first_y| {
            [
                TouchPoint {
                    id: 1,
                    origin: (0., 0.),
                    position: (0., first_y),
                },
                TouchPoint {
                    id: 2,
                    origin: (28., -10.),
                    position: (28., -10.),
                },
            ]
        };
        assert!(
            pan.update(Vec2::new(14., -12.5), None, &points(-15.))
                .is_none()
        );
        let first = pan
            .update(Vec2::new(14., -15.), None, &points(-20.))
            .unwrap();
        assert!(first.claim);
        assert_eq!(first.scroll.unwrap().1, (0., 3.));
        context.scroll_to(0., 3.).unwrap();
        let next = pan
            .update(Vec2::new(14., -18.), None, &points(-26.))
            .unwrap();
        assert!(!next.claim);
        assert_eq!(next.scroll.unwrap().1, (0., 6.));
    });
}

#[test]
fn opposite_contacts_are_combined_before_any_scroll_is_applied() {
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
        let mut pan = Pan::new(Vec2::new(14., 0.), route(), None, &[]);
        let mut points = [
            TouchPoint {
                id: 1,
                origin: (0., 0.),
                position: (0., -40.),
            },
            TouchPoint {
                id: 2,
                origin: (28., 0.),
                position: (28., 40.),
            },
        ];
        assert!(pan.update(Vec2::new(14., 0.), None, &points).is_none());
        points[1].position.1 = 10.;
        let step = pan.update(Vec2::new(14., -15.), None, &points).unwrap();
        assert!(step.claim);
        assert_eq!(step.scroll.unwrap().1, (0., 13.));

        let mut pan = Pan::new(Vec2::new(14., 0.), route(), None, &[]);
        let three = [
            TouchPoint {
                id: 1,
                origin: (0., 0.),
                position: (0., -4.),
            },
            TouchPoint {
                id: 2,
                origin: (14., 0.),
                position: (14., -4.),
            },
            TouchPoint {
                id: 3,
                origin: (28., 0.),
                position: (28., -4.),
            },
        ];
        let step = pan.update(Vec2::new(14., -4.), None, &three).unwrap();
        assert!(step.claim);
        assert_eq!(step.scroll.unwrap().1, (0., 4.));
    });
}

#[test]
fn a_contact_lifting_before_scroll_retires_the_pending_gesture() {
    let points = [
        TouchPoint {
            id: 1,
            origin: (0., 0.),
            position: (0., -8.),
        },
        TouchPoint {
            id: 2,
            origin: (28., -12.),
            position: (28., -22.),
        },
    ];
    for remaining in [&points[..1], &points[1..]] {
        let mut pan = Pan::new(Vec2::new(14., -15.), Vec::new(), None, &points);
        assert!(!pan.change_contacts(Vec2::new(14., -18.), None, remaining));
    }
    let mut pan = Pan::new(Vec2::ZERO, Vec::new(), None, &points[..1]);
    assert!(pan.change_contacts(Vec2::new(14., -15.), None, &points));
    assert!(!pan.change_contacts(Vec2::new(28., -22.), None, &points[1..]));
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
        let mut drag = Pan::new(Vec2::ZERO, route(), None, &[]);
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

        let mut next_drag = Pan::new(Vec2::ZERO, route(), None, &[]);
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
    assert_eq!(
        rail.delta(Vec2::new(22., 2.), Vec2::new(7., 0.7)),
        Vec2::new(7., 0.)
    );
    assert_eq!(
        rail.delta(Vec2::new(84., 9.), Vec2::new(62., 7.)),
        Vec2::new(62., 0.)
    );
    let mut free = Rail::Pending;
    let delta = Vec2::new(3., 4.);
    assert_eq!(free.delta(Vec2::new(27., 28.), delta), delta);
    let snapshot = ScrollAreaSnapshot {
        viewport: (200., 100.),
        content: (500., 500.),
        offset: (40., 50.25),
        direction: Direction::Rtl,
    };
    let (raw, rounded) = position_after(snapshot, Vec2::new(-9.5, 0.));
    assert_eq!(raw, Vec2::new(49.5, 50.25));
    assert_eq!(rounded, Vec2::new(49., 50.25));
}
