//! Official Label grapheme order and edge checks use the same native scene as the raster witness.
#[path = "../examples/support/label_bidi_scene.rs"]
mod fixture;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
use serde_json::Value;
use std::collections::BTreeMap;

fn near(observed: f64, expected: f64, id: &str) {
    assert!(
        (observed - expected).abs() < 0.25,
        "{id}: native {observed}, Chromium {expected}"
    );
}

#[test]
#[cfg_attr(
    not(target_os = "windows"),
    ignore = "Chromium oracle uses Windows system glyph fallback"
)]
fn mixed_script_caption_order_and_cluster_edges_match_chromium() {
    let reports: Value = serde_json::from_str(fixture::BROWSER_FIXTURE).unwrap();
    let reports = reports["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 4);
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let mut scene = fixture::Scene::build(ctx).unwrap();
        for report in reports {
            scene.configure(ctx, report).unwrap();
            settled_semantic_snapshot(scene.as_mut(), ctx, (504., 176.)).unwrap();
            let cases = report["cases"].as_array().unwrap();
            assert_eq!(cases.len(), 8);
            for (label, case) in scene.labels().zip(cases) {
                let id = case["id"].as_str().unwrap();
                let caption = label.text.get_base().world_bounds();
                let row = label.get_base().world_bounds();
                near(caption.width(), case["box"][2].as_f64().unwrap(), id);
                near(
                    caption.x0 - row.x0,
                    case["relative_x"].as_f64().unwrap(),
                    id,
                );
                label
                    .text
                    .with_prepared_layout(|layout| {
                        let mut runs = layout.runs();
                        let run = runs.next().unwrap();
                        assert_eq!(run.text, case["text"].as_str().unwrap());
                        assert_eq!(run.rtl, case["direction"] == "rtl");
                        assert!(runs.next().is_none(), "{id} unexpectedly wrapped");
                        let mut edges = BTreeMap::<_, (f32, f32)>::new();
                        for glyph in run.glyphs {
                            let (left, right) = edges
                                .entry((glyph.start, glyph.end))
                                .or_insert((glyph.x, glyph.x + glyph.w));
                            *left = left.min(glyph.x);
                            *right = right.max(glyph.x + glyph.w);
                        }
                        let mut actual: Vec<_> = edges
                            .into_iter()
                            .map(|((start, end), (left, right))| {
                                (&run.text[start..end], left, right)
                            })
                            .filter(|(segment, _, _)| !segment.trim().is_empty())
                            .collect();
                        actual.sort_by(|a, b| a.1.total_cmp(&b.1));
                        let expected = case["clusters"].as_array().unwrap();
                        assert_eq!(actual.len(), expected.len(), "{id}");
                        for ((segment, left, right), cluster) in actual.into_iter().zip(expected) {
                            assert_eq!(segment, cluster["segment"].as_str().unwrap(), "{id}");
                            let x = cluster["x"].as_f64().unwrap();
                            near(f64::from(left), x, id);
                            near(f64::from(right), x + cluster["width"].as_f64().unwrap(), id);
                        }
                    })
                    .unwrap();
            }
        }
    });
}
