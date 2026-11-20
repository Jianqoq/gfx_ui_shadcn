//! Compare retained Breadcrumb layout with the pinned browser source.
#[path = "support/frames.rs"]
mod frames;
#[path = "../examples/support/breadcrumb_wrap_fixture.rs"]
mod scene;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Text,
        layout::StyleExt,
        lib::taffy::Dimension,
        prelude::*,
        testing::with_build_context,
        text::{TextStyleScope, TextWrap},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn breadcrumb_preserves_word_intrinsics_and_wraps_when_the_trail_shrinks() {
    let oracle: Value =
        serde_json::from_str(include_str!("fixtures/breadcrumb-wrap-browser.json")).unwrap();
    for (relative, digest) in oracle["sources"].as_object().unwrap() {
        let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            digest.as_str().unwrap(),
            "{relative}"
        );
    }
    let states = oracle["states"].as_array().unwrap();
    let mut failures = Vec::new();
    for profile in oracle["profiles"].as_array().unwrap() {
        let style = if profile["style"] == "vega" {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if profile["mode"] == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        for (index, part) in states[0]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .step_by(2)
        {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut trails = scene::Trails::build(ctx).unwrap();
                trails
                    .configure(ctx, &theme, part["text"].as_str().unwrap())
                    .unwrap();
                let ids = [trails.link.part.id(), trails.page.part.id()];
                let reader = ctx
                    .text_style_reader(trails.link.list.id(), TextStyleScope::SelfAndAncestors)
                    .unwrap();
                for state in states {
                    let width = &state["width"];
                    let trail_width = width.as_f64().unwrap_or(480.0) as f32;
                    let item_width = match width.as_str() {
                        Some("min-content") => Dimension::min_content(),
                        Some("max-content") => Dimension::max_content(),
                        _ => Dimension::auto(),
                    };
                    trails.link.root.width(px(trail_width));
                    trails.page.root.width(px(trail_width));
                    trails.link.item.width(item_width);
                    trails.page.item.width(item_width);
                    frames::idle(trails.as_mut(), ctx, (560., 580.)).unwrap();
                    for (offset, label) in [
                        trails.link.part.root.label.as_ref(),
                        trails.page.part.content.as_ref(),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let expected = &state["parts"][index + offset];
                        let id = expected["id"].as_str().unwrap();
                        let expected_size = [
                            expected["width"].as_f64().unwrap() as f32,
                            expected["height"].as_f64().unwrap() as f32,
                        ];
                        let expected_rows: Vec<String> =
                            serde_json::from_value(expected["rows"].clone()).unwrap();
                        let actual_rows = line_strings(label);
                        let size = ctx.tree.size(ids[offset]).unwrap();
                        if (size.0 - expected_size[0]).abs() > 0.04
                            || (size.1 - expected_size[1]).abs() > 0.04
                            || actual_rows != expected_rows
                        {
                            failures.push(format!(
                                "{style:?}/{mode:?} {width} {id}: {size:?} {actual_rows:?}, expected {expected_size:?} {expected_rows:?}",
                            ));
                        }
                    }
                    assert_eq!(ids, [trails.link.part.id(), trails.page.part.id()]);
                }
                reader.prepare(ctx).unwrap();
                if reader.source().get_ref().wrap != Some(TextWrap::BreakWord) {
                    failures.push(format!(
                        "{style:?}/{mode:?} does not preserve CSS break-word intrinsics"
                    ));
                }
            });
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn line_strings(label: &Text) -> Vec<String> {
    label
        .with_prepared_layout(|layout| {
            layout
                .runs()
                .map(|run| {
                    let start = run
                        .glyphs
                        .iter()
                        .map(|glyph| glyph.start)
                        .min()
                        .unwrap_or(0);
                    let end = run.glyphs.iter().map(|glyph| glyph.end).max().unwrap_or(0);
                    run.text[start..end].trim_end().to_owned()
                })
                .collect()
        })
        .unwrap()
}
