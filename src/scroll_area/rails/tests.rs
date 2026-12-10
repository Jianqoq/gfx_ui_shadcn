use super::*;
use crate::direction::Direction;
use crate::scroll_area::{ScrollAreaSnapshot, geometry::round_scroll_offset};

fn register(rails: &Rc<Rails>) -> anyhow::Result<Reference> {
    rails.register(Parts {
        root: ElementId::new(1),
        thumb: ElementId::new(2),
        motion: StateCell::default(),
    })
}

#[test]
fn each_wheel_listener_observes_the_previous_logical_scroll_assignment() {
    let route = WheelRoute {
        axis: ScrollOrientation::Vertical,
        direction: Direction::Ltr,
    };
    let mut snapshot = ScrollAreaSnapshot {
        viewport: (240., 160.),
        content: (240., 520.),
        ..Default::default()
    };
    let units = -1. / 1.5;
    assert!(route.apply(&mut snapshot, 0., units, round_scroll_offset));
    assert_eq!(snapshot.offset.1, 27.);
    assert!(route.apply(&mut snapshot, 0., units, round_scroll_offset));
    assert_eq!(snapshot.offset.1, 54.);
}

fn installed(part: &Reference) -> Vec<WheelRoute> {
    let mut routes = Vec::new();
    part.visit_wheel_routes(|route| routes.push(route));
    routes
}

#[test]
fn simultaneous_wheel_effects_stay_with_the_original_target_across_remount() {
    let rails = Rails::new(StateCell::default());
    let axis = ScrollOrientation::Vertical;
    let route = WheelRoute {
        axis,
        direction: Direction::Ltr,
    };
    let base = register(&rails).unwrap();
    let extra = register(&rails).unwrap();
    for part in [&base, &extra] {
        part.prepare(axis, true, false).unwrap();
        part.stage_wheel(Some(route));
    }
    assert!(installed(&base).is_empty());
    assert_eq!(installed(&extra), [route, route]);

    extra.prepare(axis, false, false).unwrap();
    extra.stage_wheel(None);
    assert!(installed(&base).is_empty());
    assert!(installed(&extra).is_empty());

    // The native widget is retained while its source-equivalent host is replaced.
    extra.prepare(axis, true, false).unwrap();
    extra.stage_wheel(Some(route));
    assert!(installed(&base).is_empty());
    assert_eq!(installed(&extra), [route]);
}

#[test]
fn changing_one_effect_rebinds_it_without_moving_an_unrelated_listener() {
    let rails = Rails::new(StateCell::default());
    let axis = ScrollOrientation::Horizontal;
    let ltr = WheelRoute {
        axis,
        direction: Direction::Ltr,
    };
    let rtl = WheelRoute {
        axis,
        direction: Direction::Rtl,
    };
    let earlier = register(&rails).unwrap();
    earlier.prepare(axis, true, false).unwrap();
    earlier.stage_wheel(Some(ltr));
    assert_eq!(installed(&earlier), [ltr]);

    let later = register(&rails).unwrap();
    later.prepare(axis, true, false).unwrap();
    later.stage_wheel(Some(ltr));
    assert_eq!(installed(&earlier), [ltr]);
    assert_eq!(installed(&later), [ltr]);

    earlier.stage_wheel(Some(rtl));
    assert!(installed(&earlier).is_empty());
    assert_eq!(installed(&later), [ltr, rtl]);
    drop(earlier);
    assert_eq!(installed(&later), [ltr]);
    rails.retire();
    assert!(installed(&later).is_empty());
}

#[test]
fn an_earlier_bar_does_not_supply_pointer_geometry_after_the_current_ref_is_removed() {
    let rails = Rails::new(StateCell::default());
    let axis = ScrollOrientation::Vertical;
    let geometry = |span| BarGeometry::calculate(100., 500., span, 2., 0.).unwrap();
    let first = register(&rails).unwrap();
    first.prepare(axis, true, false).unwrap();
    first.publish_track(Some(Track {
        origin: 4.,
        input: geometry(100.),
        thumb: ElementId::new(1),
    }));
    let second = register(&rails).unwrap();
    second.prepare(axis, true, false).unwrap();
    second.publish_track(Some(Track {
        origin: 20.,
        input: geometry(64.),
        thumb: ElementId::new(2),
    }));
    assert!(!first.is_current(&rails, axis));
    assert!(second.is_current(&rails, axis));
    assert_eq!(rails.track(axis).unwrap().origin, 20.);
    assert_eq!(rails.track(axis).unwrap().input.span, 64.);
    assert_eq!(rails.track(axis).unwrap().thumb, ElementId::new(2));

    second.prepare(axis, false, false).unwrap();
    assert!(rails.track(axis).is_none());
    assert!(!first.is_current(&rails, axis));
}

#[test]
fn changing_axis_clears_the_previous_ref_and_retirement_rejects_updates() {
    let rails = Rails::new(StateCell::default());
    let part = register(&rails).unwrap();
    let previous = ScrollOrientation::Vertical;
    let next = ScrollOrientation::Horizontal;
    part.prepare(previous, true, false).unwrap();
    assert!(part.is_current(&rails, previous));
    part.prepare(next, true, false).unwrap();
    assert!(rails.current(previous).is_none());
    assert!(part.is_current(&rails, next));

    rails.retire();
    assert!(part.prepare(next, true, false).is_err());
    assert!(register(&rails).is_err());
}
