use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Text,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    item::{Item, ItemDescription, ItemEvents, ItemProps, ItemSize},
    theme::Theme,
};
const COPY: &str = "This long description tests the actual two line clamp and the ellipsis at the end of the second line. The remaining text must not increase the height of the item or escape its content area.";
#[component(hierarchy:root {description {text}})]
struct Row {
    #[child]
    root: Item,
    #[child]
    description: ItemDescription,
    #[child]
    text: Text,
}
#[test]
fn description_projects_a_real_second_line_ellipsis_and_keeps_original_copy() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut row = Row::build(ctx).unwrap();
        let size = StateCell::new(ItemSize::Default);
        row.root
            .configure(
                ctx,
                &theme,
                ItemProps {
                    size_source: Some(&size),
                    ..Default::default()
                },
                ItemEvents::default(),
            )
            .unwrap();
        row.root.width(px(260.));
        row.description.configure(ctx, &theme).unwrap();
        row.description.width(px(180.));
        row.text.text(COPY.to_owned());
        for (mode, height) in [
            (ItemSize::Default, 42.),
            (ItemSize::Xs, 36.),
            (ItemSize::Default, 42.),
        ] {
            size.set(mode);
            semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
            let buffer = row.text.get_buffer();
            assert_eq!(buffer.lines[0].text(), COPY);
            assert!(
                row.text.line_clamp_marker().is_some(),
                "clipping alone is not a line clamp"
            );
            assert!(
                buffer.layout_runs().count() > 2,
                "hidden source lines remain prepared"
            );
            drop(buffer);
            assert_eq!(row.text.get_size().1, height);
            assert_eq!(row.description.get_base().get_size().1, height);
            let selection = row.text.selection_handle();
            selection.select_all();
            assert_eq!(selection.selected_text().as_deref(), Some(COPY));
        }
        row.text.text("Short description".to_owned());
        semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        assert!(row.text.line_clamp_marker().is_none());
        assert_eq!(row.text.get_size().1, 21.);
    });
}

#[test]
fn description_preserves_the_source_paragraph_role() {
    use gfx_ui_shadcn::gfx_ui::semantics::SemanticRole;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut row = Row::build(ctx).unwrap();
        row.root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        row.root.width(px(260.));
        row.description.configure(ctx, &theme).unwrap();
        row.description.automation_id("description");
        row.text.text("Paragraph content".to_owned());
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("description")
                .unwrap()
                .role,
            SemanticRole::Paragraph
        );
    });
}

#[cfg(windows)]
#[path = "../examples/support/item_inline_fixture.rs"]
mod inline_fixture;

#[cfg(windows)]
#[test]
fn rtl_item_link_uses_browser_fallback_advance_and_preserves_its_source() {
    use gfx_ui_shadcn::{
        gfx_ui::{semantics::SemanticRole, testing::settled_semantic_snapshot},
        style::Style,
        theme::{FONT_INTER, Mode},
    };

    let browser: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/inline-descriptions-browser.json")).unwrap();
    for (style_name, style) in [("nova", Style::Nova), ("vega", Style::Vega)] {
        for (mode_name, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
            let case = browser
                .as_array()
                .unwrap()
                .iter()
                .find(|case| {
                    case["name"] == "rtl"
                        && case["style"] == style_name
                        && case["mode"] == mode_name
                })
                .unwrap();
            let expected = &case["phases"][0]["state"]["links"][0];
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut page = inline_fixture::Page::build(ctx).unwrap();
                inline_fixture::configure_case(&mut page, ctx, &Theme::new(mode, style), "rtl")
                    .unwrap();
                let snapshot = settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();

                let link = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.role == SemanticRole::Link)
                    .unwrap();
                assert_eq!(link.name.as_deref(), expected["text"].as_str());
                assert_eq!(link.url.as_deref(), Some("#notes"));
                for (edge, actual) in [
                    ("x", link.bounds.x),
                    ("y", link.bounds.y),
                    ("width", link.bounds.width),
                    ("height", link.bounds.height),
                ] {
                    let expected = expected["box"][edge].as_f64().unwrap();
                    assert!(
                        (f64::from(actual) - expected).abs() < 0.03,
                        "{style_name}/{mode_name} {edge}: native {actual}, Chromium {expected}",
                    );
                }
            });
        }
    }
}
