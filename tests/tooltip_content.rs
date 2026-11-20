//! Actual native standalone TooltipContent, not an input/controller parity claim.
#[path = "../examples/support/tooltip_content_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, elements::Text, testing::with_build_context, var::StateCell},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
    tooltip::*,
};
#[test]
fn native_tooltip_content_matches_all_official_physical_and_logical_side_boxes() {
    let scenes: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/tooltips-browser-layout.json")).unwrap();
    assert_eq!(scenes.len(), 16);
    for scene in scenes {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut native = fixture::Scene::build(ctx).unwrap();
            native
                .configure(
                    ctx,
                    if scene["style"] == "nova" {
                        Style::Nova
                    } else {
                        Style::Vega
                    },
                    if scene["mode"] == "light" {
                        Mode::Light
                    } else {
                        Mode::Dark
                    },
                    scene["rtl"].as_bool().unwrap(),
                    if scene["flow"] == "rtl" {
                        gfx_ui_shadcn::direction::Direction::Rtl
                    } else {
                        gfx_ui_shadcn::direction::Direction::Ltr
                    },
                )
                .unwrap();
            let snapshot = frames::idle(native.as_mut(), ctx, (640.0, 840.0)).unwrap();
            for source in scene["nodes"].as_array().unwrap() {
                let id = source["id"].as_str().unwrap();
                if id.ends_with("-arrow") {
                    assert!(
                        snapshot.unique_node_by_automation_id(id).is_none(),
                        "decorative arrow is aria-hidden"
                    );
                    continue;
                }
                let n = snapshot.unique_node_by_automation_id(id).unwrap();
                for (key, value) in [
                    ("x", n.bounds.x),
                    ("y", n.bounds.y),
                    ("width", n.bounds.width),
                    ("height", n.bounds.height),
                ] {
                    let expected = source["box"][key].as_f64().unwrap();
                    assert!(
                        (f64::from(value) - expected).abs() < 0.04,
                        "{} rtl={} {id} {key}: {value} vs {expected}",
                        scene["style"],
                        scene["rtl"]
                    );
                }
                if id.ends_with("-popup") {
                    assert_eq!(
                        n.role,
                        gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::Generic
                    );
                    assert!(n.focusable && !n.invokable);
                    assert_eq!(n.expanded, None);
                }
            }
        });
    }
}
#[test]
fn tooltip_defaults_flips_live_and_rejected_reconfiguration_keeps_its_original_owner_sources() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut content = TooltipContent::<Text>::build(ctx).unwrap();
        let theme = Theme::default();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 80.0,
            y: 80.0,
            width: 100.0,
            height: 32.0,
        }));
        content
            .configure(ctx, &theme, TooltipContentProps::new(&anchor))
            .unwrap();
        content.body_mut().text("Tooltip".to_owned());
        let id = content.body_mut().id();
        frames::idle(content.as_mut(), ctx, (640.0, 840.0)).unwrap();
        assert_eq!(content.placement().get_val().unwrap().side, Side::Top);
        assert!(
            content
                .configure(
                    ctx,
                    &theme,
                    TooltipContentProps {
                        position: Position {
                            side_offset: f64::NAN,
                            ..Default::default()
                        },
                        ..TooltipContentProps::new(&StateCell::new(None))
                    }
                )
                .is_err()
        );
        anchor.set(Some(AnchorRect {
            x: 80.0,
            y: 1.0,
            width: 100.0,
            height: 32.0,
        }));
        frames::idle(content.as_mut(), ctx, (640.0, 840.0)).unwrap();
        assert_eq!(content.placement().get_val().unwrap().side, Side::Bottom);
        assert_eq!(content.body_mut().id(), id);
        with_build_context(|foreign| {
            let _colliding = TooltipContent::<Text>::build(foreign).unwrap();
            assert!(
                content
                    .configure(foreign, &theme, TooltipContentProps::new(&anchor))
                    .is_err()
            );
        });
        ctx.remove(content.id()).unwrap();
        assert!(
            content
                .configure(ctx, &theme, TooltipContentProps::new(&anchor))
                .is_err()
        );
    });
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {content})]
struct DirectionHost {
    #[child]
    root: gfx_ui_shadcn::direction::DirectionProvider<gfx_ui_shadcn::gfx_ui::elements::Rect>,
    #[child]
    content: TooltipContent<Text>,
}
#[test]
fn live_dom_flow_and_logical_context_are_independent_and_keep_the_native_body() {
    use gfx_ui_shadcn::direction::Direction;
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut host = DirectionHost::build(ctx).unwrap();
        let logical = StateCell::new(Direction::Rtl);
        let flow = StateCell::new(Direction::Ltr);
        host.root.configure(ctx, Some(&logical)).unwrap();
        let theme = Theme::default();
        theme.provide_window_text_style(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 80.0,
            y: 80.0,
            width: 100.0,
            height: 32.0,
        }));
        let position = StateCell::new(Position {
            side: Side::Top,
            align: Align::Start,
            ..Default::default()
        });
        host.content
            .configure(
                ctx,
                &theme,
                TooltipContentProps {
                    position_source: Some(&position),
                    layout_direction: Some(&flow),
                    ..TooltipContentProps::new(&anchor)
                },
            )
            .unwrap();
        host.content.inner.popup.automation_id("content");
        host.content.body_mut().text("Tooltip".to_owned());
        let id = host.content.body_mut().id();
        let first = frames::idle(host.as_mut(), ctx, (640.0, 840.0)).unwrap();
        assert_eq!(
            first
                .unique_node_by_automation_id("content")
                .unwrap()
                .bounds
                .x,
            80.0
        );
        flow.set(Direction::Rtl);
        let next = frames::idle(host.as_mut(), ctx, (640.0, 840.0)).unwrap();
        assert_eq!(
            next.unique_node_by_automation_id("content")
                .unwrap()
                .bounds
                .x,
            118.0
        );
        position.set(Position {
            side: Side::InlineStart,
            align: Align::Center,
            ..Default::default()
        });
        frames::idle(host.as_mut(), ctx, (640.0, 840.0)).unwrap();
        assert_eq!(
            host.content.placement().get_val().unwrap().side,
            Side::Right
        );
        logical.set(Direction::Ltr);
        frames::idle(host.as_mut(), ctx, (640.0, 840.0)).unwrap();
        assert_eq!(host.content.placement().get_val().unwrap().side, Side::Left);
        assert_eq!(host.content.body_mut().id(), id);
    });
}

#[test]
fn default_dynamic_body_preserves_the_source_gap_between_separately_authored_children() {
    use gfx_ui_shadcn::{gfx_ui::elements::DynChildren, theme::FONT_FAMILY};
    let source: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/tooltip-composition.json")).unwrap();
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let a = &source["anchor"];
        let n = |key: &str| a[key].as_f64().unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: n("x"),
            y: n("y"),
            width: n("width"),
            height: n("height"),
        }));
        let mut content = TooltipContent::<DynChildren>::build(ctx).unwrap();
        content
            .configure(
                ctx,
                &Theme::default(),
                TooltipContentProps {
                    position: Position {
                        side: Side::Top,
                        align: Align::Start,
                        ..Default::default()
                    },
                    ..TooltipContentProps::new(&anchor)
                },
            )
            .unwrap();
        content.inner.popup.automation_id("popup");
        for (i, label) in ["First", "Second"].into_iter().enumerate() {
            content
                .body()
                .push_with(move |text: &mut Box<Text>, _| {
                    text.text(label.to_owned())
                        .family(FONT_FAMILY)
                        .automation_id(format!("child-{i}"));
                    Ok(())
                })
                .unwrap();
        }
        let snapshot = frames::idle(content.as_mut(), ctx, (640.0, 840.0)).unwrap();
        for (id, expected) in [
            ("popup", &source["popup"]),
            ("child-0", &source["children"][0]),
            ("child-1", &source["children"][1]),
        ] {
            let b = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
            for (field, actual) in [
                ("x", b.x),
                ("y", b.y),
                ("width", b.width),
                ("height", b.height),
            ] {
                assert!(
                    (f64::from(actual) - expected[field].as_f64().unwrap()).abs() < 0.04,
                    "separate source children {id} {field}: {actual} vs {}",
                    expected[field]
                );
            }
        }
    });
}

#[test]
fn live_tooltip_offsets_use_measured_boxes_and_recover_on_the_same_native_body() {
    use gfx_ui_shadcn::gfx_ui::{layout::StyleExt, prelude::px, var::State};
    use std::{cell::Cell, rc::Rc};

    with_build_context(|ctx| {
        let mut content = TooltipContent::<Text>::build(ctx).unwrap();
        let anchor = StateCell::new(None);
        let measured = Rc::new(Cell::new(None));
        let seen = measured.clone();
        let offsets = State::new(PositionOffsets::default().with_side(move |geometry| {
            seen.set(Some(geometry));
            geometry.anchor.height / 2.0 + geometry.positioner.width / 8.0
        }));
        content
            .configure(
                ctx,
                &Theme::default(),
                TooltipContentProps {
                    offsets: Some(&offsets),
                    ..TooltipContentProps::new(&anchor)
                },
            )
            .unwrap();
        let body_id = content.body_mut().id();
        let popup_id = content.popup_id();
        content.inner.popup.width(px(128.0)).height(px(42.0));
        anchor.set(Some(AnchorRect {
            x: 145.0,
            y: 102.0,
            width: 50.0,
            height: 30.0,
        }));
        assert_eq!(
            measured.get(),
            None,
            "a pending popup has no measured dimensions"
        );
        frames::idle(content.as_mut(), ctx, (328.0, 234.0)).unwrap();
        let geometry = measured.get().unwrap();
        assert_eq!(
            geometry.positioner,
            OffsetSize {
                width: 128.0,
                height: 42.0
            }
        );
        assert_eq!(
            geometry.anchor,
            OffsetSize {
                width: 50.0,
                height: 30.0
            }
        );
        let first = content.placement().get_val().unwrap();
        assert_eq!((first.side, first.y), (Side::Top, 29.0));
        offsets.set(PositionOffsets::default().with_side(|_| f64::NAN));
        assert_eq!(content.placement().get_val(), Some(first));
        let error = frames::idle(content.as_mut(), ctx, (328.0, 234.0))
            .err()
            .expect("invalid callback offsets reach the native frame error reporter");
        assert!(error.to_string().contains("invalid anchored geometry"));
        content.inner.popup.width(px(152.0));
        offsets
            .set(PositionOffsets::default().with_side(|geometry| geometry.positioner.width / 4.0));
        frames::idle(content.as_mut(), ctx, (328.0, 234.0)).unwrap();
        assert_eq!(content.placement().get_val().unwrap().y, 22.0);
        offsets.set(PositionOffsets::default());
        frames::idle(content.as_mut(), ctx, (328.0, 234.0)).unwrap();
        assert_eq!(content.placement().get_val().unwrap().y, 56.0);
        assert_eq!(content.body_mut().id(), body_id);
        assert_eq!(content.popup_id(), popup_id);
    });
}
