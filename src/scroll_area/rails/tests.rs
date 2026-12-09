use super::*;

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
    }));
    let second = rails.register().unwrap();
    second.update(axis, true, (20., 64.)).unwrap();
    second.publish_track(Some(Track {
        origin: 20.,
        input: geometry(64.),
    }));
    assert!(!first.is_current(&rails, axis));
    assert!(second.is_current(&rails, axis));
    assert_eq!(rails.track(axis).unwrap().origin, 20.);
    assert_eq!(rails.track(axis).unwrap().input.span, 64.);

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
