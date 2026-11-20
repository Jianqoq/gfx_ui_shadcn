//! Browser-derived inline layout directions for all Bubble parts.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    bubble::{
        Bubble, BubbleAlign, BubbleContent, BubbleContentRender, BubbleGroup, BubbleProps,
        BubbleReactions, BubbleReactionsProps, BubbleSide,
    },
    button::ButtonEvents,
    data::SourceElement,
    dialog::{DialogAction, DialogActionState, DialogButton, DialogButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;

trait ProbeContent: Widget + StyleExt + 'static {
    fn configure_probe(self: &mut Box<Self>, ctx: &mut BuildContext, theme: &Theme);
    fn label(&self) -> &Text;
}

#[component(hierarchy:root { label })]
struct Plain {
    #[child]
    root: BubbleContent,
    #[child]
    label: Text,
}
impl ProbeContent for Plain {
    fn configure_probe(self: &mut Box<Self>, ctx: &mut BuildContext, theme: &Theme) {
        self.root.configure(ctx, theme).unwrap();
        self.label.text("Reply".to_owned()).automation_id("label");
    }

    fn label(&self) -> &Text {
        &self.label
    }
}
impl ProbeContent for BubbleContentRender<DialogButton> {
    fn configure_probe(self: &mut Box<Self>, ctx: &mut BuildContext, theme: &Theme) {
        self.root
            .configure_action(
                ctx,
                theme,
                DialogButtonProps {
                    label: "Reply",
                    ..Default::default()
                },
                DialogActionState {
                    disabled: &StateCell::new(false),
                    expanded: None,
                    has_popup: false,
                },
                ButtonEvents::default(),
            )
            .unwrap();
        self.configure_render(ctx, theme, SourceElement::Button)
            .unwrap();
        self.root.label.automation_id("label");
    }

    fn label(&self) -> &Text {
        &self.root.label
    }
}
impl ProbeContent for BubbleContentRender<TextLink> {
    fn configure_probe(self: &mut Box<Self>, ctx: &mut BuildContext, theme: &Theme) {
        self.root
            .configure(
                ctx,
                theme,
                None,
                TextLinkProps {
                    label: "Reply",
                    href: Some("#reply"),
                    ..Default::default()
                },
                TextLinkEvents::new(|_, _| Ok(())),
            )
            .unwrap();
        self.configure_render(ctx, theme, SourceElement::Link)
            .unwrap();
        self.root.label.automation_id("label");
    }

    fn label(&self) -> &Text {
        &self.root.label
    }
}

#[component(hierarchy:outer {host {group {bubble {content reactions { first second }}}}})]
struct Scene<C: ProbeContent> {
    #[child]
    outer: LayoutDirectionProvider<Rect>,
    #[child]
    host: LayoutDirectionProvider<DirectionProvider<Rect>>,
    #[child]
    group: BubbleGroup,
    #[child]
    bubble: Bubble,
    #[child]
    content: C,
    #[child]
    reactions: BubbleReactions,
    #[child]
    first: Rect,
    #[child]
    second: Rect,
}

fn id_value<'a>(state: &'a Value, id: &str) -> &'a Value {
    state["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == id)
        .unwrap()
}

fn compare<C: ProbeContent>(theme: &Theme, states: &[Value], id: &str, errors: &mut Vec<String>) {
    let end = id != "start-top";
    let top = matches!(id, "start-top" | "button" | "nested-ltr");
    let physical_left = matches!(id, "start-top" | "anchor" | "nested-ltr");
    let local_ltr = matches!(id, "nested-ltr" | "provider-only");
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::<C>::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Ltr);
        scene.outer.configure(ctx, &direction).unwrap();
        scene
            .outer
            .width(px(460.0))
            .flex_direction(flex_column())
            .align_items(align_start());
        if local_ltr {
            scene.host.configure(ctx, LayoutDirection::Ltr).unwrap();
        } else {
            scene.host.configure(ctx, &direction).unwrap();
        }
        let behavior = StateCell::new(if id == "provider-only" {
            Direction::Rtl
        } else {
            Direction::Ltr
        });
        scene.host.root.configure(ctx, Some(&behavior)).unwrap();
        scene
            .host
            .width(px(400.0))
            .flex_direction(flex_column())
            .automation_id("host");
        theme.provide_text_style(ctx, scene.host.id()).unwrap();
        scene.group.configure(ctx).unwrap();
        scene
            .bubble
            .configure(
                ctx,
                BubbleProps {
                    align: if end {
                        BubbleAlign::End
                    } else {
                        BubbleAlign::Start
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .bubble
            .width(px(240.0))
            .height(px(72.0))
            .automation_id("shell");
        scene.content.configure_probe(ctx, theme);
        scene
            .content
            .width(px(150.0))
            .height(px(38.0))
            .automation_id("content");
        scene
            .reactions
            .configure(
                ctx,
                theme,
                BubbleReactionsProps {
                    side: if top {
                        BubbleSide::Top
                    } else {
                        BubbleSide::Bottom
                    },
                    align: if physical_left {
                        BubbleAlign::Start
                    } else {
                        BubbleAlign::End
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        scene.reactions.automation_id("reactions");
        scene
            .first
            .width(px(10.0))
            .height(px(8.0))
            .automation_id("first");
        scene
            .second
            .width(px(14.0))
            .height(px(8.0))
            .automation_id("second");
        let original = [scene.bubble.id(), scene.content.id(), scene.reactions.id()];
        for state in states {
            let expected = id_value(state, id);
            let dir = state["direction"].as_str().unwrap();
            direction.set(if dir == "rtl" {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            });
            let snapshot = frames::idle(scene.as_mut(), ctx, (500.0, 250.0)).unwrap();
            assert_eq!(
                original,
                [scene.bubble.id(), scene.content.id(), scene.reactions.id()]
            );
            let bounds = |name| snapshot.unique_node_by_automation_id(name).unwrap().bounds;
            let host = bounds("host");
            for part in ["shell", "content", "reactions", "first", "second"] {
                let r = bounds(part);
                let actual = [r.x - host.x, r.y - host.y, r.width, r.height];
                for (axis, (native, browser)) in actual
                    .into_iter()
                    .zip(expected[part].as_array().unwrap())
                    .enumerate()
                {
                    let browser = browser.as_f64().unwrap();
                    if (f64::from(native) - browser).abs() > 0.04 {
                        errors.push(format!("{id} {dir} {part}[{axis}] {native} vs {browser}"));
                    }
                }
            }
            let left = scene
                .content
                .label()
                .with_prepared_layout(|layout| {
                    layout
                        .runs()
                        .flat_map(|run| run.glyphs.iter().map(|g| g.x))
                        .fold(f32::INFINITY, f32::min)
                })
                .unwrap();
            let actual = bounds("label").x - bounds("content").x + left;
            let browser = expected["textLeft"].as_f64().unwrap();
            if (f64::from(actual) - browser).abs() > 0.05 {
                errors.push(format!("{id} {dir} text left {actual} vs {browser}"));
            }
        }
    });
}

#[test]
fn bubble_parts_follow_authored_layout_direction_and_keep_physical_reaction_insets() {
    use sha2::{Digest, Sha256};
    let expected: Value = serde_json::from_str(include_str!(
        "fixtures/bubble-inline-direction-browser.json"
    ))
    .unwrap();
    for (filename, sha256) in expected["sources"].as_object().unwrap() {
        let source =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(filename)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            sha256.as_str().unwrap(),
            "{filename}"
        );
    }
    let states = expected["states"].as_array().unwrap();
    assert_eq!(states.len(), 3);
    let mut errors = Vec::new();
    for profile in expected["themes"].as_array().unwrap() {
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
        for name in ["start-top", "end-bottom", "nested-ltr", "provider-only"] {
            compare::<Plain>(&theme, states, name, &mut errors);
        }
        compare::<BubbleContentRender<TextLink>>(&theme, states, "anchor", &mut errors);
        compare::<BubbleContentRender<DialogButton>>(&theme, states, "button", &mut errors);
    }
    assert!(
        errors.is_empty(),
        "{} mismatches\n{}",
        errors.len(),
        errors.into_iter().take(23).collect::<Vec<_>>().join("\n")
    );
}
