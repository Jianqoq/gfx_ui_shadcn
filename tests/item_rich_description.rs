#[path = "../examples/support/item_rich_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
#[path = "support/frames.rs"]
mod frames;
#[test]
fn mixed_description_follows_actual_line_heights_instead_of_a_fixed_pixel_cap() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/inline-descriptions-browser.json")).unwrap();
    let mut compared = 0;
    for case in reference
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["name"] == "mixed-metrics")
    {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let style = if case["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let mode = if case["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            };
            let theme = Theme::new(mode, style);
            let mut page = fixture::Page::build(ctx).unwrap();
            fixture::configure_case(&mut page, ctx, &theme, "mixed-metrics").unwrap();
            let snapshot = frames::idle(page.as_mut(), ctx, (760., 540.)).unwrap();
            let bounds = snapshot
                .unique_node_by_automation_id("description")
                .unwrap()
                .bounds;
            let expected = &case["phases"][0]["state"]["box"];
            for (field, value) in [
                ("x", bounds.x),
                ("y", bounds.y),
                ("width", bounds.width),
                ("height", bounds.height),
            ] {
                assert!(
                    (f64::from(value) - expected[field].as_f64().unwrap()).abs() < 0.03,
                    "{style:?}/{mode:?}/{field}: native={value}, browser={}",
                    expected[field]
                );
            }
            assert_eq!(page.text.get_size().1, bounds.height);
            let source = page.text.editing_handle().text();
            assert_eq!(source, case["phases"][0]["state"]["text"].as_str().unwrap());
            let buffer = page.text.get_buffer();
            assert!(
                buffer
                    .layout_runs()
                    .flat_map(|run| run.glyphs)
                    .any(|glyph| glyph.font_size == 18.)
            );
            assert!(
                buffer.layout_runs().count() > 2,
                "clamping keeps complete source geometry"
            );
            let marker = page.text.line_clamp_marker().unwrap();
            assert!(
                marker.cursor.index <= 50,
                "the browser ends its original second line after plus"
            );
            compared += 1;
        });
    }
    assert_eq!(compared, 4, "missing actual browser mixed-font evidence");
}

#[test]
fn global_clamp_edges_match_the_actual_source_boxes_and_keep_complete_copy() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/inline-descriptions-browser.json")).unwrap();
    let specs: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/inline-description-cases.json")).unwrap();
    let names = [
        "hard-breaks",
        "empty-second-line",
        "explicit-height",
        "unbroken-word",
        "nowrap",
        "narrow-marker",
        "colored-spans",
    ];
    let mut compared = 0;
    for case in reference
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| names.contains(&case["name"].as_str().unwrap()))
    {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let style = if case["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let mode = if case["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            };
            let theme = Theme::new(mode, style);
            let name = case["name"].as_str().unwrap();
            let mut page = fixture::Page::build(ctx).unwrap();
            fixture::configure_case(&mut page, ctx, &theme, name).unwrap();
            let snapshot = frames::idle(page.as_mut(), ctx, (760., 540.)).unwrap();
            let bounds = snapshot
                .unique_node_by_automation_id("description")
                .unwrap()
                .bounds;
            let expected = &case["phases"][0]["state"]["box"];
            for (field, value) in [
                ("x", bounds.x),
                ("y", bounds.y),
                ("width", bounds.width),
                ("height", bounds.height),
            ] {
                assert!(
                    (f64::from(value) - expected[field].as_f64().unwrap()).abs() < 0.03,
                    "{name}/{style:?}/{mode:?}/{field}: native={value}, browser={}",
                    expected[field]
                );
            }
            let spec = specs
                .as_array()
                .unwrap()
                .iter()
                .find(|spec| spec["name"] == name)
                .unwrap();
            let source: String = spec["runs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|run| {
                    if run["break"] == true {
                        "\n"
                    } else {
                        run["text"].as_str().unwrap()
                    }
                })
                .collect();
            assert_eq!(page.text.editing_handle().text(), source);
            assert_eq!(
                page.text.line_clamp_marker().is_some(),
                !matches!(name, "unbroken-word" | "nowrap")
            );
            if name == "explicit-height" {
                assert_eq!(page.text.get_buffer().layout_runs().count(), 4);
            }
            compared += 1;
        });
    }
    assert_eq!(compared, names.len() * 4);
}
