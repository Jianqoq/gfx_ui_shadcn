//! All seven parts in an external typed hierarchy, against the same installed-source fixture.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    card::{
        Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardProps,
        CardSectionProps, CardTitle,
    },
    gfx_ui::{
        self,
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        text::{TextStyle, TextWeight},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

#[component(hierarchy:root {
    scene_heading
    card {
        header { title {heading} description {copy} action {edit} }
        content {body}
        footer {submit}
    }
})]
struct Composition {
    #[child]
    root: Rect,
    #[child]
    scene_heading: Text,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Text,
    #[child]
    description: CardDescription,
    #[child]
    copy: Text,
    #[child]
    action: CardAction,
    #[child]
    edit: Button,
    #[child]
    content: CardContent,
    #[child]
    body: Text,
    #[child]
    footer: CardFooter,
    #[child]
    submit: Button,
}

fn find<'a>(node: &'a serde_json::Value, id: &str) -> Option<&'a serde_json::Value> {
    if node["id"] == id {
        return Some(node);
    }
    node["children"]
        .as_array()?
        .iter()
        .find_map(|child| find(child, id))
}

#[test]
fn all_card_parts_in_a_static_external_hierarchy_match_the_official_source() {
    let input: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/card-cases.json")).unwrap();
    let browser: serde_json::Value =
        serde_json::from_str(include_str!("../docs/screenshots/browser-cards.json")).unwrap();
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(gfx_ui_shadcn::theme::Mode::Light, style);
            let mut tree = Composition::build(ctx).unwrap();
            tree.root
                .width(px(520.0))
                .height(px(1000.0))
                .pad(px(24.0))
                .flex_direction(flex_column())
                .gap(px(24.0));
            ctx.provide_text_style(
                tree.id(),
                TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(14.0),
                    line_height: Some(20.0.into()),
                    weight: Some(TextWeight::NORMAL),
                    ..Default::default()
                },
            )
            .unwrap();
            tree.scene_heading
                .text("Card · composition".to_owned())
                .font_size(16.0)
                .line_height(24.0)
                .weight(TextWeight::MEDIUM);
            tree.card
                .configure(ctx, &theme, CardProps::default())
                .unwrap();
            tree.header
                .configure(ctx, &theme, CardSectionProps::default())
                .unwrap();
            tree.title.configure(ctx, &theme).unwrap();
            tree.description.configure(ctx, &theme).unwrap();
            tree.action.configure(ctx, &theme).unwrap();
            tree.content.configure(ctx, &theme).unwrap();
            tree.footer
                .configure(ctx, &theme, CardSectionProps::default())
                .unwrap();
            macro_rules! mark { ($($field:ident => $id:literal),* $(,)?) => {$({
                tree.$field.automation_id(concat!("light-default", $id));
            })*}; }
            mark!(card=>"", header=>"-header", title=>"-title", description=>"-description",
                action=>"-action", content=>"-content", footer=>"-footer");
            for (text, name) in [
                (&mut tree.heading, "heading"),
                (&mut tree.copy, "copy"),
                (&mut tree.body, "body"),
            ] {
                let id = format!("default-{name}");
                text.text(
                    find(&input["composition"][0], &id).unwrap()["text"]
                        .as_str()
                        .unwrap()
                        .to_owned(),
                )
                .automation_id(format!("light-{id}"));
            }
            for (button, name) in [(&mut tree.edit, "edit"), (&mut tree.submit, "submit")] {
                let id = format!("default-{name}");
                let label = find(&input["composition"][0], &id).unwrap()["text"]
                    .as_str()
                    .unwrap();
                button
                    .configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label,
                            size: ButtonSize::Sm,
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )
                    .unwrap();
                button.automation_id(format!("light-{id}"));
            }
            let snapshot = frames::idle(&mut *tree, ctx, (520.0, 1000.0)).unwrap();
            let name = if style == Style::Nova { "nova" } else { "vega" };
            let expected = browser
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["style"] == name && row["group"] == "composition")
                .unwrap();
            let mut compared = 0;
            for row in expected["rows"].as_array().unwrap() {
                let id = row["id"].as_str().unwrap();
                if !id.starts_with("light-default") {
                    continue;
                }
                let actual = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                for (key, value) in [
                    ("x", actual.x),
                    ("y", actual.y),
                    ("width", actual.width),
                    ("height", actual.height),
                ] {
                    let target = row["box"][key].as_f64().unwrap();
                    assert!(
                        (f64::from(value) - target).abs() < 0.03,
                        "{name}/{id}/{key}: static {value}, browser {target}"
                    );
                }
                compared += 1;
            }
            assert_eq!(compared, 12);
            assert_eq!(
                snapshot
                    .unique_node_by_automation_id("light-default-title")
                    .unwrap()
                    .heading_level,
                None
            );
            assert!(
                snapshot
                    .unique_node_by_automation_id("light-default-edit")
                    .unwrap()
                    .invokable
            );
        });
    }
}
