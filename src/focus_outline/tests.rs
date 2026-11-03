use gfx_ui::lib::peniko::kurbo::{Point, Rect};
fn area(poly: &[Point]) -> f64 {
    poly.iter()
        .zip(poly.iter().cycle().skip(1))
        .take(poly.len())
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f64>()
        * 0.5
}
fn contains(polys: &[Vec<Point>], p: Point) -> bool {
    let mut inside = false;
    for poly in polys {
        for (a, b) in poly
            .iter()
            .zip(poly.iter().cycle().skip(1))
            .take(poly.len())
        {
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
    }
    inside
}
#[test]
fn wrapped_fragments_keep_gaps_and_merge_only_their_actual_expanded_regions() {
    let fragments = [Rect::new(40., 0., 100., 17.), Rect::new(0., 21., 120., 38.)];
    let inner = super::region::contours(&fragments.map(|r| r.inflate(1., 1.))).unwrap();
    let outer = super::region::contours(&fragments.map(|r| r.inflate(2., 2.))).unwrap();
    assert_eq!(inner.len(), 2);
    assert_eq!(outer.len(), 1);
    assert_eq!(inner.iter().map(|p| area(p)).sum::<f64>(), 3496.);
    assert_eq!(outer.iter().map(|p| area(p)).sum::<f64>(), 3948.);
    assert!(
        !contains(&inner, Point::new(10., 5.)),
        "a bounding rectangle incorrectly captures this gap"
    );
    assert!(contains(&inner, Point::new(50., 5.)));
}
#[test]
fn overlap_duplicates_and_input_order_do_not_add_internal_edges_or_cancel_coverage() {
    let mut rects = vec![
        Rect::new(0., 0., 10., 10.),
        Rect::new(5., 5., 15., 15.),
        Rect::new(0., 0., 10., 10.),
    ];
    for _ in 0..rects.len() {
        let paths = super::region::contours(&rects).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(area(&paths[0]), 175.);
        assert_eq!(paths[0].len(), 8);
        assert!(contains(&paths, Point::new(7., 7.)));
        assert!(!contains(&paths, Point::new(14., 2.)));
        rects.rotate_left(1);
    }
}
#[test]
fn holes_keep_opposite_winding_and_point_contacts_remain_separate_contours() {
    let border = [
        Rect::new(0., 0., 30., 10.),
        Rect::new(0., 20., 30., 30.),
        Rect::new(0., 10., 10., 20.),
        Rect::new(20., 10., 30., 20.),
    ];
    let paths = super::region::contours(&border).unwrap();
    assert_eq!(paths.len(), 2);
    assert_eq!(paths.iter().map(|p| area(p)).sum::<f64>(), 800.);
    assert!(!contains(&paths, Point::new(15., 15.)));
    assert!(contains(&paths, Point::new(5., 5.)));
    assert!(paths.iter().any(|p| area(p) < 0.));
    let paths =
        super::region::contours(&[Rect::new(0., 0., 10., 10.), Rect::new(10., 10., 20., 20.)])
            .unwrap();
    assert_eq!(paths.len(), 2);
    assert_eq!(paths.iter().map(|p| area(p)).sum::<f64>(), 200.);
}
#[test]
fn empty_invalid_fractional_and_large_coordinates_are_handled_without_integer_truncation() {
    assert!(super::region::contours(&[]).unwrap().is_empty());
    assert!(
        super::region::contours(&[Rect::new(2., 1., 2., 30.)])
            .unwrap()
            .is_empty()
    );
    assert!(super::region::contours(&[Rect::new(0., 0., f64::NAN, 10.)]).is_err());
    assert!(super::region::contours(&[Rect::new(3., 0., 1., 5.)]).is_err());
    for (start, size) in [(-3.25, 2.5), (1e20, 1e20)] {
        let paths = super::region::contours(&[Rect::new(start, start, start + size, start + size)])
            .unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].len(), 4);
        assert!((area(&paths[0]) / (size * size) - 1.).abs() < 1e-12);
    }
}

#[test]
fn outline_geometry_is_cached_across_integer_motion_and_theme_changes() {
    use gfx_ui::{build::Widget, elements::Icon, testing::with_build_context};
    with_build_context(|ctx| {
        let mut icon = Icon::build(ctx).unwrap();
        let bindings = crate::bindings::Bindings::default();
        bindings.attach(ctx, icon.id()).unwrap();
        let theme = crate::theme::Theme::default();
        let mut outline = super::AutoOutline::default();
        outline.bind(&mut icon, &bindings, &theme);
        let fragments = [(40., 2., 60., 17.), (0., 23., 120., 17.)];
        let first_bounds = outline
            .prepare(&mut icon, &fragments, (24.25, 24.5))
            .unwrap();
        let pointer = outline.geometry.get_ref().inner.0.as_ptr();
        assert!(first_bounds.width() > 120. && first_bounds.height() > 38.);
        assert_eq!(
            outline
                .prepare(&mut icon, &fragments, (27.25, 31.5))
                .unwrap(),
            first_bounds
        );
        assert_eq!(outline.geometry.get_ref().inner.0.as_ptr(), pointer);
        theme.set_mode(crate::theme::Mode::Dark);
        assert_eq!(outline.geometry.get_ref().inner.0.as_ptr(), pointer);
        let shifted = outline
            .prepare(&mut icon, &fragments, (24.75, 24.))
            .unwrap();
        assert_ne!(shifted, first_bounds);
        let retained = outline.geometry.get_ref().clone();
        assert!(
            outline
                .prepare(&mut icon, &[(0., 0., f32::NAN, 17.)], (0., 0.))
                .is_err()
        );
        assert!(*outline.geometry.get_ref() == retained);
        assert!(
            outline
                .prepare(&mut icon, &[], (0., 0.))
                .unwrap()
                .is_zero_area()
        );
        assert!(
            outline
                .geometry
                .get_ref()
                .draws(gfx_ui::Color::BLACK)
                .0
                .is_empty()
        );
    });
}

#[test]
fn half_pixel_fitting_keeps_extent_and_direction_across_integer_translations() {
    for phase in [(-0.5, -0.5), (0.5, 0.5)] {
        let geometry = super::Geometry::new(&[(0., 0., 10., 10.)], phase).unwrap();
        assert_eq!(geometry.bounds, Rect::new(-2.5, -2.5, 13.5, 13.5));
        let negative = super::Geometry::new(&[(-10., -10., 10., 10.)], phase).unwrap();
        assert_eq!(negative.bounds, Rect::new(-12.5, -12.5, 3.5, 3.5));
    }
}
