//! Source-derived layout and native lifecycle tests for the four Bubble parts.
#[path = "../examples/support/bubble_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    bubble::*,
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::with_build_context,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[test]
fn all_native_bubble_parts_match_the_actual_official_browser_boxes() {
    let scenes: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/bubbles-browser.json")).unwrap();
    assert_eq!(scenes.len(), 4);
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
                )
                .unwrap();
            let snapshot = frames::idle(native.as_mut(), ctx, (640.0, 840.0)).unwrap();
            assert!(snapshot.nodes.iter().all(|n| !n.focusable && !n.invokable));
            for source in scene["nodes"].as_array().unwrap() {
                let node = snapshot
                    .unique_node_by_automation_id(source["id"].as_str().unwrap())
                    .unwrap();
                for (key, actual) in [
                    ("x", node.bounds.x),
                    ("y", node.bounds.y),
                    ("width", node.bounds.width),
                    ("height", node.bounds.height),
                ] {
                    let expected = source["box"][key].as_f64().unwrap();
                    assert!(
                        (f64::from(actual) - expected).abs() < 0.04,
                        "{} {key}: {actual} vs {expected}",
                        source["id"]
                    );
                }
            }
        });
    }
}

#[test]
fn bubble_text_and_visible_reaction_counts_are_readable_without_focus() {
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut native = fixture::Scene::build(ctx).unwrap();
                native.configure(ctx, style, mode).unwrap();
                let snapshot = frames::idle(native.as_mut(), ctx, (640.0, 840.0)).unwrap();
                for (owner_id, expected) in [
                    ("default-start-content", "default / start"),
                    ("default-end-content", "default / end"),
                    ("default-start-reactions", "+2"),
                    ("default-end-reactions", "+2"),
                ] {
                    let owner = snapshot.unique_node_by_automation_id(owner_id).unwrap();
                    let label = snapshot
                        .nodes
                        .iter()
                        .find(|node| {
                            node.parent == Some(owner.id) && node.name.as_deref() == Some(expected)
                        })
                        .unwrap_or_else(|| {
                            panic!("{style:?}/{mode:?}/{owner_id}: missing text {expected}")
                        });
                    assert_eq!(label.role, SemanticRole::Label);
                    assert!(!label.focusable && !label.invokable);
                }
                assert_eq!(
                    snapshot
                        .nodes
                        .iter()
                        .filter(|node| node.name.as_deref() == Some("+2"))
                        .count(),
                    4,
                    "hidden reaction counts must be absent from the accessibility tree"
                );
            });
        }
    }
}

#[component(hierarchy:root {bubble {content {label}}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    bubble: Bubble,
    #[child]
    content: BubbleContent,
    #[child]
    label: Text,
}
fn host(ctx: &mut BuildContext, variant: &StateCell<BubbleVariant>) -> Box<Host> {
    let mut host = Host::build(ctx).unwrap();
    host.root
        .width(px(400.0))
        .height(px(160.0))
        .flex_direction(flex_column());
    Theme::default()
        .provide_text_style(ctx, host.root.id())
        .unwrap();
    host.bubble
        .configure(
            ctx,
            BubbleProps {
                variant_source: Some(variant),
                ..Default::default()
            },
        )
        .unwrap();
    host.content.configure(ctx, &Theme::default()).unwrap();
    host.label.text("Retained bubble".to_owned());
    host
}
#[test]
fn live_variants_preserve_content_and_reconfiguration_retires_the_old_source() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let old = StateCell::new(BubbleVariant::Default);
        let mut host = host(ctx, &old);
        let id = host.content.id();
        frames::idle(host.as_mut(), ctx, (400.0, 160.0)).unwrap();
        let initial = ctx.tree.layout(id).unwrap().size.height;
        old.set(BubbleVariant::Ghost);
        frames::idle(host.as_mut(), ctx, (400.0, 160.0)).unwrap();
        assert!((initial - ctx.tree.layout(id).unwrap().size.height - 16.0).abs() < 0.001);
        assert_eq!(host.content.id(), id);
        let next = StateCell::new(BubbleVariant::Outline);
        host.bubble
            .configure(
                ctx,
                BubbleProps {
                    variant_source: Some(&next),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(host.as_mut(), ctx, (400.0, 160.0)).unwrap();
        old.set(BubbleVariant::Destructive);
        frames::idle(host.as_mut(), ctx, (400.0, 160.0)).unwrap();
        assert!((ctx.tree.layout(id).unwrap().size.height - initial).abs() < 0.001);
        next.set(BubbleVariant::Ghost);
        frames::idle(host.as_mut(), ctx, (400.0, 160.0)).unwrap();
        assert!((ctx.tree.layout(id).unwrap().size.height - initial + 16.0).abs() < 0.001);
    });
}
#[test]
fn foreign_windows_and_retired_parts_cannot_replace_live_bubble_configuration() {
    with_build_context(|first| {
        let mut bubble = Bubble::build(first).unwrap();
        bubble.configure(first, BubbleProps::default()).unwrap();
        let id = bubble.id();
        with_build_context(|second| {
            let _collision = Bubble::build(second).unwrap();
            assert!(bubble.configure(second, BubbleProps::default()).is_err());
        });
        bubble.configure(first, BubbleProps::default()).unwrap();
        first.remove(id).unwrap();
        assert!(bubble.configure(first, BubbleProps::default()).is_err());
    });
}

#[component(hierarchy:root {bubble {content {label} reactions {reaction_label}}})]
struct ReactionHost {
    #[child]
    root: Rect,
    #[child]
    bubble: Bubble,
    #[child]
    content: BubbleContent,
    #[child]
    label: Text,
    #[child]
    reactions: BubbleReactions,
    #[child]
    reaction_label: Text,
}
#[test]
fn reaction_positions_follow_actual_size_and_live_side_without_rebuilding_content() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut host = ReactionHost::build(ctx).unwrap();
        let theme = Theme::default();
        theme.provide_text_style(ctx, host.root.id()).unwrap();
        host.root
            .width(px(400.0))
            .height(px(240.0))
            .pad(px(30.0))
            .flex_direction(flex_column());
        host.bubble.configure(ctx, BubbleProps::default()).unwrap();
        host.bubble.width(px(200.0));
        host.content.configure(ctx, &theme).unwrap();
        host.content.width(px(200.0)).height(px(100.0));
        host.label.text("Content".to_owned());
        let side = StateCell::new(BubbleSide::Top);
        let align = StateCell::new(BubbleAlign::Start);
        host.reactions
            .configure(
                ctx,
                &theme,
                BubbleReactionsProps {
                    side_source: Some(&side),
                    align_source: Some(&align),
                    ..Default::default()
                },
            )
            .unwrap();
        host.reactions.automation_id("reaction");
        host.bubble.automation_id("bubble");
        host.reaction_label.text("+2".to_owned());
        let label = host.reaction_label.id();
        for (s, a, line) in [
            (BubbleSide::Top, BubbleAlign::Start, 20.0),
            (BubbleSide::Bottom, BubbleAlign::End, 20.0),
            (BubbleSide::Bottom, BubbleAlign::Start, 40.0),
            (BubbleSide::Top, BubbleAlign::End, 40.0),
        ] {
            side.set(s);
            align.set(a);
            host.reaction_label.line_height(line);
            let snapshot = frames::idle(host.as_mut(), ctx, (400.0, 240.0)).unwrap();
            let root = snapshot
                .unique_node_by_automation_id("bubble")
                .unwrap()
                .bounds;
            let r = snapshot
                .unique_node_by_automation_id("reaction")
                .unwrap()
                .bounds;
            let x = if a == BubbleAlign::Start {
                root.x + 12.0
            } else {
                root.x + root.width - r.width - 12.0
            };
            let y = if s == BubbleSide::Top {
                root.y - r.height * 0.75
            } else {
                root.y + root.height - r.height * 0.25
            };
            assert!(
                (r.x - x).abs() < 0.001 && (r.y - y).abs() < 0.001,
                "reaction percentage translation must follow settled size: {s:?} {a:?} {line}: {r:?}"
            );
            assert_eq!(host.reaction_label.id(), label);
        }
    });
}
