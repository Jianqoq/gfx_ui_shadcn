//! Source containing blocks, including caller-positioned wrappers and live resets.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    bubble::{
        Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactions, BubbleReactionsProps,
        BubbleSide,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        layout::StyleExt,
        lib::taffy::Position,
        macros::component,
        prelude::*,
        testing::with_build_context,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};

trait Wrapper: Widget + StyleExt + 'static {
    fn configure_wrapper(&mut self, ctx: &mut BuildContext, theme: &Theme);
}

impl Wrapper for BubbleGroup {
    fn configure_wrapper(&mut self, ctx: &mut BuildContext, _: &Theme) {
        self.configure(ctx).unwrap();
    }
}

impl Wrapper for BubbleContent {
    fn configure_wrapper(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        self.configure(ctx, theme).unwrap();
        // Exercise the source's containing block independently of the hard native clip.
        self.position(Position::Static);
    }
}

impl Wrapper for Rect {
    fn configure_wrapper(&mut self, _: &mut BuildContext, _: &Theme) {
        self.position(Position::Static);
    }
}

#[component(hierarchy:viewport {outer {shell {wrapper {reaction {chip}}}}})]
struct Scene<W: Wrapper> {
    #[child]
    viewport: Rect,
    #[child]
    outer: Rect,
    #[child]
    shell: Bubble,
    #[child]
    wrapper: W,
    #[child]
    reaction: BubbleReactions,
    #[child]
    chip: Rect,
}

fn compare<W: Wrapper>(id: &str, theme: &Theme, states: &[Value], errors: &mut Vec<String>) {
    with_build_context(|ctx| {
        let mut scene = Scene::<W>::build(ctx).unwrap();
        scene
            .viewport
            .width(px(460.))
            .height(px(160.))
            .pad_top(px(24.));
        scene
            .outer
            .width(px(420.))
            .height(px(120.))
            .flex_direction(flex_column())
            .automation_id("outer");
        scene.shell.configure(ctx, Default::default()).unwrap();
        scene
            .shell
            .width(px(240.))
            .height(px(76.))
            .margin_left(px(15.))
            .margin_top(px(6.))
            .automation_id("shell");
        let top = id.ends_with("-top");
        scene
            .reaction
            .configure(
                ctx,
                theme,
                BubbleReactionsProps {
                    side: if top {
                        BubbleSide::Top
                    } else {
                        BubbleSide::Bottom
                    },
                    align: if top {
                        BubbleAlign::Start
                    } else {
                        BubbleAlign::End
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        scene.reaction.automation_id("reaction");
        scene
            .chip
            .width(px(14.))
            .height(px(8.))
            .flex_shrink(0.)
            .automation_id("chip");

        let retained = [scene.wrapper.id(), scene.reaction.id()];
        for state in states {
            let phase = state["phase"].as_str().unwrap();
            let expected = state["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id)
                .unwrap();
            scene.wrapper.configure_wrapper(ctx, theme);
            scene
                .wrapper
                .width(px(122.))
                .height(px(38.))
                .margin_left(px(25.))
                .margin_top(px(15.))
                .automation_id("wrapper");
            if phase == "positioned" {
                scene.wrapper.position(Position::Relative);
            }
            let snapshot = frames::idle(scene.as_mut(), ctx, (460., 170.)).unwrap();
            assert_eq!(retained, [scene.wrapper.id(), scene.reaction.id()]);
            let bounds = |part| snapshot.unique_node_by_automation_id(part).unwrap().bounds;
            let outer = bounds("outer");
            let chip = bounds("chip");
            let point = (chip.x + chip.width / 2., chip.y + chip.height / 2.);
            let mut hits = BoxHitTestResult::new();
            scene.hit_test(&mut hits, point, None).unwrap();
            let hit = hits
                .entries()
                .iter()
                .any(|entry| entry.target == scene.chip.id());
            let expected_hit = expected["hit"].as_bool().unwrap();
            if hit != expected_hit {
                errors.push(format!("{id} {phase} pointer hit {hit} vs {expected_hit}"));
            }
            for part in ["shell", "wrapper", "reaction", "chip"] {
                let b = bounds(part);
                for (axis, (actual, goal)) in [b.x - outer.x, b.y - outer.y, b.width, b.height]
                    .into_iter()
                    .zip(expected[part].as_array().unwrap())
                    .enumerate()
                {
                    let goal = goal.as_f64().unwrap();
                    if (f64::from(actual) - goal).abs() > 0.02 {
                        errors.push(format!("{id} {phase} {part}[{axis}] {actual} vs {goal}"));
                    }
                }
            }
        }
    });
}

fn check_profiles(check: impl Fn(&Theme, &[Value], &mut Vec<String>)) {
    let oracle: Value =
        serde_json::from_str(include_str!("fixtures/bubble-positioning-browser.json")).unwrap();
    for (name, expected) in oracle["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let source = std::fs::read(path).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            expected.as_str().unwrap(),
            "{name}"
        );
    }
    let states = oracle["states"].as_array().unwrap();
    let mut differences = Vec::new();
    assert_eq!(states.len(), 3);
    for profile in oracle["themes"].as_array().unwrap() {
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        check(&theme, states, &mut differences);
    }
    assert!(
        differences.is_empty(),
        "{} mismatches\n{}",
        differences.len(),
        differences
            .into_iter()
            .take(32)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn nested_reactions_use_the_nearest_source_positioned_box() {
    check_profiles(|theme, states, differences| {
        for id in ["group-top", "group-bottom"] {
            compare::<BubbleGroup>(id, theme, states, differences);
        }
        compare::<Rect>("custom-bottom", theme, states, differences);
    });
}

#[test]
#[ignore = "gfx_ui applies the native hard clip to absolute descendants of static content"]
fn positioned_reactions_escape_a_static_content_clip_like_the_source() {
    check_profiles(|theme, states, differences| {
        for id in ["content-top", "content-bottom"] {
            compare::<BubbleContent>(id, theme, states, differences);
        }
    });
}
