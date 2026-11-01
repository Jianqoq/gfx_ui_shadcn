//! A real font/reference contract, independent of either rasterizer's pixel coverage.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Text,
        layout::StyleExt,
        lib::taffy::Dimension,
        testing::{semantic_snapshot, with_build_context},
        text::{TextWeight, TextWrap},
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[test]
fn bundled_inter_medium_uses_the_official_browser_glyph_advance() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut text = Text::build(ctx).unwrap();
        text.text("Toggle disabled".to_owned())
            .family(FONT_FAMILY)
            .weight(TextWeight::MEDIUM)
            .font_size(14.0)
            .line_height(20.0)
            .width(Dimension::fit_content());
        text.wrap(TextWrap::None);
        semantic_snapshot(text.as_mut(), ctx, (300.0, 60.0)).unwrap();
        let glyphs = text
            .get_buffer()
            .layout_runs()
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
            .collect::<Vec<_>>();
        for id in glyphs {
            assert!(
                ctx.font_system
                    .db()
                    .with_face_data(id, |bytes, _| bytes == FONT_INTER)
                    .unwrap(),
                "the native component must resolve the same bundled Inter file as the official browser fixture"
            );
        }
        let advance = text
            .get_buffer()
            .layout_runs()
            .map(|run| run.line_w)
            .fold(0.0_f32, f32::max);
        // Chromium Canvas with the pinned Inter file, 14px / 500, normal kerning/variations.
        // LayoutUnit rounds DOM boxes to 1/64px; shaping itself retains this precise advance.
        assert!(
            (advance - 106.066_41).abs() < 0.001,
            "native Inter advance differs from the browser: {advance}"
        );
        assert_eq!(
            text.measure_text_size("Toggle disabled", ctx.font_system).0,
            advance
        );
    });
}

#[test]
fn native_line_baselines_match_the_installed_browser_across_sizes_and_weights() {
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../docs/screenshots/browser-typography-metrics.json"
    ))
    .unwrap();
    let samples = reference["samples"].as_array().unwrap();
    assert_eq!(samples.len(), 48);
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        for sample in samples {
            let size = sample["fontSize"].as_f64().unwrap() as f32;
            let height: f32 = sample["lineHeight"]
                .as_str()
                .unwrap()
                .trim_end_matches("px")
                .parse()
                .unwrap();
            let weight = sample["fontWeight"].as_u64().unwrap() as u16;
            let mut text = Text::build(ctx).unwrap();
            text.text(sample["text"].as_str().unwrap().to_owned())
                .family(FONT_FAMILY)
                .weight(TextWeight(weight))
                .font_size(size)
                .line_height(height)
                .width(Dimension::fit_content())
                .wrap(TextWrap::None);
            semantic_snapshot(text.as_mut(), ctx, (300.0, 80.0)).unwrap();
            let buffer = text.get_buffer();
            let run = gfx_ui_shadcn::gfx_ui::text::text_layout_runs(&buffer)
                .next()
                .unwrap();
            assert_eq!(
                f64::from(run.line_y),
                sample["baseline"].as_f64().unwrap(),
                "{size}px/{height}px weight {weight}"
            );
            assert_eq!(
                f64::from(text.get_size().1),
                sample["boxHeight"].as_f64().unwrap()
            );
            assert_eq!(run.line_w, buffer.layout_runs().next().unwrap().line_w);
        }
    });
}
