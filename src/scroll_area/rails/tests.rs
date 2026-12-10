use super::*;
use crate::direction::Direction;
use crate::scroll_area::{ScrollAreaSnapshot, geometry::round_scroll_offset};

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
    let base = rails.register().unwrap();
    let extra = rails.register().unwrap();
    for part in [&base, &extra] {
        part.update(axis, true, (10., 100.)).unwrap();
        part.stage_wheel(Some(route));
    }
    assert!(installed(&base).is_empty());
    assert_eq!(installed(&extra), [route, route]);

    extra.update(axis, false, (10., 100.)).unwrap();
    extra.stage_wheel(None);
    assert!(installed(&base).is_empty());
    assert!(installed(&extra).is_empty());

    // The native widget is retained while its source-equivalent host is replaced.
    extra.update(axis, true, (10., 100.)).unwrap();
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
    let earlier = rails.register().unwrap();
    earlier.update(axis, true, (100., 10.)).unwrap();
    earlier.stage_wheel(Some(ltr));
    assert_eq!(installed(&earlier), [ltr]);

    let later = rails.register().unwrap();
    later.update(axis, true, (80., 20.)).unwrap();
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
    let first = rails.register().unwrap();
    first.update(axis, true, (10., 100.)).unwrap();
    first.publish_track(Some(Track {
        origin: 4.,
        input: geometry(100.),
        thumb: ElementId::new(1),
    }));
    let second = rails.register().unwrap();
    second.update(axis, true, (20., 64.)).unwrap();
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

    second.update(axis, false, (20., 64.)).unwrap();
    assert!(rails.track(axis).is_none());
    assert!(!first.is_current(&rails, axis));
}

#[test]
fn last_attached_axis_ref_controls_corner_and_detach_has_no_invented_fallback() {
    let corner = StateCell::new((0., 0.));
    let rails = Rails::new(corner.clone());
    rails.overflow(true);
    let vertical = rails.register().unwrap();
    let horizontal = rails.register().unwrap();
    let extra = rails.register().unwrap();
    vertical
        .update(ScrollOrientation::Vertical, true, (18., 158.))
        .unwrap();
    horizontal
        .update(ScrollOrientation::Horizontal, true, (220., 22.))
        .unwrap();
    assert_eq!(corner.get_val(), (18., 22.));
    extra
        .update(ScrollOrientation::Vertical, true, (26., 158.))
        .unwrap();
    assert_eq!(corner.get_val(), (26., 22.));
    drop(extra);
    assert_eq!(corner.get_val(), (0., 22.));
    vertical
        .update(ScrollOrientation::Vertical, true, (18., 158.))
        .unwrap();
    assert_eq!(corner.get_val(), (0., 22.));
    vertical
        .update(ScrollOrientation::Vertical, false, (18., 158.))
        .unwrap();
    vertical
        .update(ScrollOrientation::Vertical, true, (18., 158.))
        .unwrap();
    assert_eq!(corner.get_val(), (18., 22.));
}
#[test]
fn axis_switch_overflow_and_retirement_do_not_leave_stale_corner_dimensions() {
    let corner = StateCell::new((0., 0.));
    let rails = Rails::new(corner.clone());
    let part = rails.register().unwrap();
    rails.overflow(true);
    part.update(ScrollOrientation::Vertical, true, (18., 158.))
        .unwrap();
    part.update(ScrollOrientation::Horizontal, true, (220., 22.))
        .unwrap();
    assert_eq!(corner.get_val(), (0., 22.));
    rails.overflow(false);
    assert_eq!(corner.get_val(), (0., 0.));
    rails.overflow(true);
    assert_eq!(corner.get_val(), (0., 22.));
    assert!(
        part.update(ScrollOrientation::Horizontal, true, (f32::NAN, 22.))
            .is_err()
    );
    assert_eq!(corner.get_val(), (0., 22.));
    rails.retire();
    assert!(
        part.update(ScrollOrientation::Horizontal, true, (220., 30.))
            .is_err()
    );
    assert!(rails.register().is_err());
}
