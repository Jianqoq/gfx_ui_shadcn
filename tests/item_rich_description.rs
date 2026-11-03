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
            fixture::configure(&mut page, ctx, &theme).unwrap();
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
                buffer
                    .layout_runs()
                    .any(|run| run.glyphs.iter().any(|glyph| glyph.start == glyph.end))
            );
            compared += 1;
        });
    }
    assert_eq!(compared, 4, "missing actual browser mixed-font evidence");
}
