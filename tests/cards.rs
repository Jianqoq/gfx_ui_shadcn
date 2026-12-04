#[path = "../examples/support/card_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    card::{Card, CardDescription, CardHeader, CardProps, CardSectionProps, CardTitle, InlineText},
    gfx_ui::{
        build::Widget, elements::DynChildren, macros::component, semantics::AutomationBounds,
        testing::with_build_context,
    },
    prose::{InlineContent, InlineLink, InlineNode, TextLinkEvents},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;
fn assert_bounds(label: &str, actual: AutomationBounds, expected: &Value) {
    for (key, value) in [
        ("x", actual.x),
        ("y", actual.y),
        ("width", actual.width),
        ("height", actual.height),
    ] {
        let target = expected[key].as_f64().unwrap();
        assert!(
            (f64::from(value) - target).abs() < 0.03,
            "{label}/{key}: native {value}, browser {target}"
        );
    }
}

#[test]
fn independent_card_compositions_match_official_installed_layouts() {
    let browser: serde_json::Value =
        serde_json::from_str(include_str!("../docs/screenshots/browser-cards.json")).unwrap();
    for style in [Style::Nova, Style::Vega] {
        for group in fixture::cases().as_object().unwrap().keys() {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut root = DynChildren::build(ctx).unwrap();
                fixture::populate(&mut root, style, group).unwrap();
                let snapshot = frames::idle(&mut *root, ctx, (1040.0, 1000.0)).unwrap();
                let name = if style == Style::Nova { "nova" } else { "vega" };
                let reference = browser
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["style"] == name && r["group"] == group.as_str())
                    .unwrap();
                for expected in reference["rows"].as_array().unwrap() {
                    let id = expected["id"].as_str().unwrap();
                    if expected["box"]["width"].as_f64().unwrap() == 0.0 {
                        continue;
                    }
                    let node = snapshot
                        .unique_node_by_automation_id(id)
                        .unwrap_or_else(|| panic!("missing {name}/{group}/{id}"));
                    assert_bounds(
                        &format!("{name}/{group}/{id}"),
                        node.bounds,
                        &expected["box"],
                    );
                }
                if let Some(anchors) = reference[group.as_str()]["anchors"].as_array() {
                    for expected in anchors {
                        let id = expected["id"].as_str().unwrap();
                        let node = fixture::inline_anchor(&snapshot, id)
                            .unwrap_or_else(|| panic!("missing {name}/{group}/{id}"));
                        let href = expected["href"].as_str();
                        assert!(node.visible);
                        assert_eq!(node.name.as_deref(), expected["name"].as_str());
                        assert_eq!(node.url.as_deref(), href);
                        assert_eq!(node.focusable, href.is_some());
                        assert_eq!(node.invokable, href.is_some());
                        assert_bounds(
                            &format!("{name}/{group}/{id}"),
                            node.bounds,
                            &expected["box"],
                        );
                    }
                }
            });
        }
    }
}

#[component(hierarchy:card {header {title {heading} description {copy}}})]
struct InlineCard {
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    description: CardDescription,
    #[child]
    heading: InlineText,
    #[child]
    copy: InlineText,
}

#[test]
fn card_inline_segment_break_matches_explicitly_collapsed_link_geometry() {
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let theme = Theme::new(mode, style);
                theme.provide_window_text_style(ctx).unwrap();
                let mut card = InlineCard::build(ctx).unwrap();
                card.card
                    .configure(ctx, &theme, CardProps::default())
                    .unwrap();
                card.header
                    .configure(ctx, &theme, CardSectionProps::default())
                    .unwrap();
                card.title.configure(ctx, &theme).unwrap();
                card.description.configure(ctx, &theme).unwrap();

                let mut capture = |label| {
                    for (paragraph, location) in [
                        (&mut card.heading, "#title"),
                        (&mut card.copy, "#description"),
                    ] {
                        let content = InlineContent::new([
                            InlineNode::text("A\u{200b}"),
                            InlineNode::Link(InlineLink {
                                id: location.to_owned(),
                                href: Some(location.to_owned()),
                                accessible_name: None,
                                children: vec![InlineNode::Group(vec![InlineNode::text(label)])],
                            }),
                            InlineNode::text(" C"),
                        ])
                        .unwrap();
                        paragraph
                            .configure(
                                ctx,
                                &theme,
                                None,
                                content,
                                TextLinkEvents::new(|_, _| Ok(())),
                            )
                            .unwrap();
                    }
                    let snapshot = frames::idle(card.as_mut(), ctx, (300., 150.)).unwrap();
                    let rendered = snapshot
                        .nodes
                        .iter()
                        .filter(|node| node.name.as_deref() == Some("A\u{200b}B C"))
                        .count();
                    assert_eq!(rendered, 2);
                    ["#title", "#description"].map(|location| {
                        let link = snapshot
                            .nodes
                            .iter()
                            .find(|node| node.url.as_deref() == Some(location))
                            .unwrap();
                        assert_eq!(link.name.as_deref(), Some("B"));
                        assert!(link.visible && link.focusable && link.invokable);
                        assert!(link.bounds.width > 0.0);
                        link.bounds
                    })
                };
                let control = capture("B");
                let actual = capture("\n\tB");
                assert_eq!(actual, control);
            });
        }
    }
}
