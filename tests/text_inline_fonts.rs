//! Independent browser font-content rectangles, including larger nested glyphs.
use gfx_ui_shadcn::gfx_ui::lib::cosmic_text::Cursor;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{Text, TextSelection},
        layout::StyleExt,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        text::{RichText, TextSpan, TextSpanStyle, TextWeight},
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[test]
fn native_inline_font_boxes_match_browser_metrics_across_sizes_weights_and_nested_fonts() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/inline-font-metrics-browser.json")).unwrap();
    let mut failures = Vec::new();
    for row in fixture["rows"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut text = Text::build(ctx).unwrap();
            let size = row["size"].as_f64().unwrap() as f32;
            let weight = TextWeight(row["weight"].as_u64().unwrap() as u16);
            text.family(FONT_FAMILY)
                .font_size(size)
                .line_height(row["line"].as_f64().unwrap() as f32)
                .weight(weight)
                .width(px(500.));
            let mut span = TextSpan::new("Hgpx");
            span.style = TextSpanStyle {
                font_size: row["nestedSize"].as_f64().map(|value| value as f32),
                ..Default::default()
            };
            text.rich_text(RichText::new([span]).unwrap());
            semantic_snapshot(text.as_mut(), ctx, (760., 540.)).unwrap();
            let selection = TextSelection::new(Some(Cursor::new(0, 0)), Some(Cursor::new(0, 4)));
            let original: Vec<_> = text
                .get_buffer()
                .layout_runs()
                .map(|run| run.glyphs.as_ptr())
                .collect();
            let rect = text
                .inline_range_geometry(selection, ctx.font_system)
                .unwrap()
                .rects[0];
            let expected_y =
                row["anchor"]["y"].as_f64().unwrap() - row["paragraph"]["y"].as_f64().unwrap();
            let expected_h = row["anchor"]["height"].as_f64().unwrap();
            if (f64::from(rect.1) - expected_y).abs() > 0.03
                || (f64::from(rect.3) - expected_h).abs() > 0.03
            {
                failures.push(format!(
                    "size={size} weight={} nested={} native_y_h={:?} browser_y_h={:?}",
                    weight.0,
                    row["nestedSize"],
                    (rect.1, rect.3),
                    (expected_y, expected_h)
                ));
            }
            assert_eq!(
                original,
                text.get_buffer()
                    .layout_runs()
                    .map(|run| run.glyphs.as_ptr())
                    .collect::<Vec<_>>()
            );
        });
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
