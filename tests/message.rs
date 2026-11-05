#[path = "../examples/support/message_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

fn compare_cases(intrinsic_extremes: bool) {
    let source: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/message-browser.json")).unwrap();
    for report in source["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut scene = fixture::Scene::build(ctx).unwrap();
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if report["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            scene.configure(ctx, &theme).unwrap();
            let cases = fixture::cases();
            let mut mismatches = Vec::new();
            for phase in report["phases"].as_array().unwrap() {
                if matches!(phase["name"].as_str(), Some("long" | "narrow")) != intrinsic_extremes {
                    continue;
                }
                let input = cases.iter().find(|v| v["name"] == phase["name"]).unwrap();
                scene.fixture.apply(input);
                let semantic = frames::idle(scene.as_mut(), ctx, (900., 560.)).unwrap();
                assert!(semantic.nodes.iter().all(|n| !n.focusable && !n.invokable));
                let actual = scene.fixture.read(ctx).unwrap();
                assert_eq!(actual["state"], phase["name"]);
                let boxes = actual["boxes"].as_array().unwrap();
                let expected = phase["snapshot"]["boxes"].as_array().unwrap();
                assert_eq!(boxes.len(), expected.len());
                for wanted in expected {
                    let got = boxes.iter().find(|v| v["name"] == wanted["name"]).unwrap();
                    for field in ["x", "y", "width", "height"] {
                        let a = got[field].as_f64().unwrap();
                        let b = wanted[field].as_f64().unwrap();
                        if (a - b).abs() > 0.07 {
                            mismatches.push(format!(
                                "{} {} {field}: native {a}, source {b}",
                                phase["name"], got["name"]
                            ));
                        }
                    }
                }
            }
            assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
        });
    }
}

#[test]
fn native_message_parts_match_the_official_composed_browser_states() {
    compare_cases(false);
}

// Preserve the CSS requirement instead of compensating in Message or maintaining Taffy.
#[test]
#[ignore = "Official Taffy nested fit-content remeasures wrapped lines; see docs/message.md"]
fn nested_fit_content_extremes_match_browser_available_width() {
    compare_cases(true);
}

#[test]
#[ignore = "Official Taffy/Cosmic nested fit-content differs from browser; see docs/message.md"]
fn official_taffy_and_cosmic_nested_fit_content_obey_css_available_width() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::{self, prelude::*};
    let mut tree = taffy::TaffyTree::<()>::new();
    tree.disable_rounding();
    let text = tree
        .new_leaf(taffy::Style {
            display: Display::Block,
            ..Default::default()
        })
        .unwrap();
    let content = tree
        .new_with_children(
            taffy::Style {
                display: Display::Block,
                size: Size {
                    width: Dimension::fit_content(),
                    height: auto(),
                },
                max_size: Size {
                    width: percent(1.),
                    height: auto(),
                },
                min_size: Size {
                    width: length(0.),
                    height: auto(),
                },
                padding: taffy::Rect {
                    left: length(13.),
                    right: length(13.),
                    top: length(9.),
                    bottom: length(9.),
                },
                ..Default::default()
            },
            &[text],
        )
        .unwrap();
    let bubble = tree
        .new_with_children(
            taffy::Style {
                flex_direction: FlexDirection::Column,
                align_self: Some(AlignSelf::FLEX_END),
                size: Size {
                    width: Dimension::fit_content(),
                    height: auto(),
                },
                max_size: Size {
                    width: percent(0.8),
                    height: auto(),
                },
                min_size: Size {
                    width: length(0.),
                    height: auto(),
                },
                ..Default::default()
            },
            &[content],
        )
        .unwrap();
    let root = tree
        .new_with_children(
            taffy::Style {
                flex_direction: FlexDirection::Column,
                size: Size {
                    width: length(140.),
                    height: auto(),
                },
                ..Default::default()
            },
            &[bubble],
        )
        .unwrap();
    use gfx_ui_shadcn::gfx_ui::lib::cosmic_text::{
        Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Wrap,
    };
    let mut fonts = FontSystem::new();
    fonts.db_mut().load_font_data(FONT_INTER.to_vec());
    let mut buffer = Buffer::new(&mut fonts, Metrics::new(14., 22.75));
    buffer.set_text(
        "A native message.",
        &Attrs::new().family(Family::Name("Inter")),
        Shaping::Advanced,
        None,
    );
    buffer.set_wrap(Wrap::WordOrGlyph);
    tree.compute_layout_with_measure(root, Size::MAX_CONTENT, |input, id, _, style| {
        assert_eq!(id, text);
        taffy::compute_leaf_layout(
            input,
            style,
            |_, _| 0.,
            |known, space| {
                if let (Some(width), Some(height)) = (known.width, known.height) {
                    return Size { width, height };
                }
                let width = match space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    AvailableSpace::MinContent => Some(0.),
                    AvailableSpace::MaxContent => None,
                };
                buffer.set_wrap(if matches!(space.width, AvailableSpace::MinContent) {
                    Wrap::Word
                } else {
                    Wrap::WordOrGlyph
                });
                buffer.set_size(width, None);
                buffer.shape_until_scroll(&mut fonts, false);
                buffer.layout_runs().fold(Size::ZERO, |s, r| Size {
                    width: s.width.max(r.line_w),
                    height: s.height.max(r.line_top + r.line_height),
                })
            },
        )
    })
    .unwrap();
    let actual = tree.layout(bubble).unwrap().size.width;
    assert!(
        (actual - 112.).abs() <= 0.07,
        "CSS available width is 112, official Taffy/Cosmic returned {actual}"
    );
}
