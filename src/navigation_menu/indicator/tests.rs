use super::NavigationMenuIndicator;
use crate::{
    style::Style,
    theme::{Mode, Theme},
};
use gfx_ui::{
    build::Widget,
    devtools::DevtoolsStyleProperty,
    layout::StyleExt,
    lib::peniko::kurbo::{Point, Rect},
    prelude::*,
    testing::with_build_context,
};

use crate::test_frames as frames;

fn radius(indicator: &NavigationMenuIndicator) -> [f32; 4] {
    let style = indicator.arrow.devtools_style_snapshot();
    [
        DevtoolsStyleProperty::RectRadiusTopLeft,
        DevtoolsStyleProperty::RectRadiusTopRight,
        DevtoolsStyleProperty::RectRadiusBottomLeft,
        DevtoolsStyleProperty::RectRadiusBottomRight,
    ]
    .map(|property| style.value(property).expect("native corner declaration"))
}

fn set_radius(theme: &Theme, value: f32) {
    let mut tokens = theme.tokens.get_val();
    tokens.radius = value;
    theme.tokens.set(tokens);
}

#[test]
fn indicator_corner_declarations_and_live_geometry_match_the_official_browser() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/navigation-indicator-browser.json"
    )))
    .unwrap();
    assert_eq!(oracle["cases"].as_array().unwrap().len(), 72);
    for case in oracle["cases"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.set_pixel_align(false);
            let theme = Theme::new(
                if case["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if case["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            set_radius(&theme, case["radius"].as_f64().unwrap() as f32);
            let mut indicator = NavigationMenuIndicator::build(ctx).unwrap();
            indicator.configure(&theme);
            indicator
                .root
                .width(px(case["root"]["box"]["width"].as_f64().unwrap() as f32))
                .height(px(case["height"].as_f64().unwrap() as f32));
            frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
            for (value, expected) in radius(&indicator)
                .into_iter()
                .zip(case["arrow"]["corners"].as_array().unwrap())
            {
                assert!(
                    (f64::from(value) - expected.as_f64().unwrap()).abs() < 0.000_01,
                    "{} {} radius {}: native {value}, browser {expected}",
                    case["style"],
                    case["mode"],
                    case["radius"]
                );
            }
            assert_eq!(indicator.arrow.get_size(), (8., 8.));
            let transform = indicator
                .arrow
                .get_base()
                .paint_transform(indicator.arrow.id(), 1.)
                .unwrap();
            let bounds = transform.transform_rect_bbox(Rect::new(0., 0., 8., 8.));
            for (actual, field) in [
                (bounds.x0, "x"),
                (bounds.y0, "y"),
                (bounds.width(), "width"),
                (bounds.height(), "height"),
            ] {
                let mut expected = case["arrow"]["box"][field].as_f64().unwrap();
                if matches!(field, "x" | "y") {
                    expected -= case["root"]["box"][field].as_f64().unwrap();
                }
                // Check the whole rotated extent, not only its rotation-invariant center.
                // Chromium quantizes relative layout to 1/64px; retain the authored 60% rule.
                assert!(
                    (actual - expected).abs() < 0.02,
                    "{case}: {field}: {actual} != {expected}"
                );
            }
            assert_eq!(case["arrow"]["rotate"], "45deg");
        });
    }
}

#[test]
fn indicator_keeps_the_official_two_layer_shadow_stack() {
    use gfx_ui::{
        Color,
        props::{RectShadow, RectShadowLayer},
    };
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                let theme = Theme::new(mode, style);
                let mut indicator = NavigationMenuIndicator::build(ctx).unwrap();
                indicator.configure(&theme);
                assert_eq!(
                    indicator.arrow.get_shadows(),
                    vec![
                        RectShadowLayer::new(
                            RectShadow::new(0., 4., 3.)
                                .outer()
                                .spread(-1.)
                                .strength(0.1),
                            Color::BLACK
                        ),
                        RectShadowLayer::new(
                            RectShadow::new(0., 2., 2.)
                                .outer()
                                .spread(-2.)
                                .strength(0.1),
                            Color::BLACK
                        ),
                    ]
                );
            });
        }
    }
}

#[test]
fn indicator_theme_rebinding_keeps_live_corners_without_recreating_the_arrow() {
    with_build_context(|ctx| {
        let first = Theme::default();
        let second = Theme::new(Mode::Dark, Style::Vega);
        set_radius(&second, 7.);
        let mut indicator = NavigationMenuIndicator::build(ctx).unwrap();
        indicator.configure(&first);
        indicator.root.width(px(100.));
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        let identity = indicator.arrow.id();
        set_radius(&first, 14.);
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        for (actual, expected) in radius(&indicator).into_iter().zip([8.4, 0., 0., 0.]) {
            assert!((actual - expected).abs() < 0.000_01);
        }
        indicator.configure(&second);
        set_radius(&first, 20.);
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        for (actual, expected) in radius(&indicator).into_iter().zip([4.2, 0., 0., 0.]) {
            assert!((actual - expected).abs() < 0.000_01);
        }
        set_radius(&second, 0.);
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        assert_eq!(radius(&indicator), [0.; 4]);
        assert_eq!(indicator.arrow.id(), identity);
    });
}

#[test]
fn indicator_default_clip_is_live_and_remains_owned_by_the_caller() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut indicator = NavigationMenuIndicator::build(ctx).unwrap();
        indicator.configure(&theme);
        indicator.root.width(px(100.));
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        assert!(indicator.root.declared_children_clip().unwrap().is_some());
        indicator.root.clip_children(false);
        indicator.configure(&theme);
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        assert!(indicator.root.declared_children_clip().unwrap().is_none());
        indicator.root.clip_children(true);
        frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
        assert!(indicator.root.declared_children_clip().unwrap().is_some());
    });
}

#[test]
fn indicator_relative_offset_tracks_height_edits_without_rebuilding_children() {
    with_build_context(|ctx| {
        ctx.set_pixel_align(false);
        let mut indicator = NavigationMenuIndicator::build(ctx).unwrap();
        indicator.configure(&Theme::default());
        indicator.root.width(px(86.25));
        let identity = indicator.arrow.id();
        for height in [6., 10., 20., 0., 6.] {
            indicator.root.height(px(height));
            frames::idle(indicator.as_mut(), ctx, (640., 420.)).unwrap();
            let center = indicator
                .arrow
                .get_base()
                .paint_transform(identity, 1.)
                .unwrap()
                * Point::new(4., 4.);
            assert!((center.x - 43.125).abs() < 0.000_01);
            assert!((center.y - (f64::from(height) * 1.6 - 4.)).abs() < 0.000_01);
            assert_eq!(indicator.arrow.id(), identity);
            assert!(indicator.root.declared_children_clip().unwrap().is_some());
        }
    });
}
