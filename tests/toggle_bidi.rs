use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        motion::MotionPolicy,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
    toggle::{
        Toggle, ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState,
        ToggleVariant,
    },
};
use serde_json::Value;
use std::collections::BTreeMap;

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>"#;

fn close(report: &Value, key: &str, actual: f64) {
    let expected = report[key].as_f64().unwrap();
    assert!(
        (expected - actual).abs() < 0.75,
        "{} {key}: browser {expected}, native {actual}",
        report["id"]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "windows"),
    ignore = "browser geometry uses Windows font fallback"
)]
fn browser_mixed_script_labels_match_prepared_bidi_order_and_inline_geometry() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/toggle-bidi-browser.json")).unwrap();
    let reports = fixture["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 4);
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let direction = StateCell::new(LayoutDirection::Ltr);
        let mut widget = LayoutDirectionProvider::<Toggle>::build(ctx).unwrap();
        widget.configure(ctx, &direction).unwrap();

        for report in reports {
            let style = if report["style"] == "nova" {
                Style::Nova
            } else {
                Style::Vega
            };
            let mode = if report["mode"] == "light" {
                Mode::Light
            } else {
                Mode::Dark
            };
            let theme = Theme::new(mode, style);
            theme.motion.set(MotionPolicy::Instant);
            let cases = report["cases"].as_array().unwrap();
            assert_eq!(cases.len(), 8);
            for sample in cases {
                let id = sample["id"].as_str().unwrap();
                let rtl = id.starts_with("rtl-");
                let source = sample["text"].as_str().unwrap();
                direction.set(if rtl {
                    LayoutDirection::Rtl
                } else {
                    LayoutDirection::Ltr
                });
                let state = ToggleState::default();
                widget
                    .root
                    .configure(
                        ctx,
                        &theme,
                        &state,
                        ToggleProps {
                            label: source,
                            icon: Some(ICON),
                            icon_position: ToggleIconPosition::InlineStart,
                            variant: ToggleVariant::Outline,
                            size: ToggleSize::Sm,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )
                    .unwrap();
                semantic_snapshot(widget.as_mut(), ctx, (480.0, 210.0)).unwrap();

                let toggle = widget.root.get_base().world_bounds();
                let text = widget.root.label.get_base().world_bounds();
                let icon = widget.root.leading.get_base().world_bounds();
                close(sample, "buttonWidth", toggle.width());
                close(sample, "labelWidth", text.width());
                close(sample, "iconX", icon.x0 - toggle.x0);
                close(sample, "labelX", text.x0 - toggle.x0);

                widget
                    .root
                    .label
                    .with_prepared_layout(|view| {
                        let mut runs = view.runs();
                        let run = runs.next().unwrap();
                        assert_eq!(run.text, source);
                        assert_eq!(run.rtl, rtl, "{id}");
                        assert!(runs.next().is_none(), "{id} wrapped");
                        let mut geometry = BTreeMap::<_, (f32, f32)>::new();
                        for glyph in run.glyphs {
                            let bounds = geometry
                                .entry((glyph.start, glyph.end))
                                .or_insert((glyph.x, glyph.x + glyph.w));
                            bounds.0 = bounds.0.min(glyph.x);
                            bounds.1 = bounds.1.max(glyph.x + glyph.w);
                        }
                        let mut visual: Vec<_> = geometry
                            .into_iter()
                            .map(|((start, end), (left, right))| {
                                (&run.text[start..end], left, right)
                            })
                            .filter(|(cluster, _, _)| !cluster.trim().is_empty())
                            .collect();
                        visual.sort_by(|a, b| a.1.total_cmp(&b.1));
                        let expected = sample["order"].as_array().unwrap();
                        assert_eq!(visual.len(), expected.len(), "{id}");
                        for ((cluster, _, _), expected) in visual.iter().zip(expected) {
                            assert_eq!(*cluster, expected.as_str().unwrap(), "{id}");
                        }
                        let expected_clusters = sample["clusters"].as_array().unwrap();
                        let mut expected_clusters: Vec<_> = expected_clusters
                            .iter()
                            .filter(|cluster| {
                                !cluster["segment"].as_str().unwrap().trim().is_empty()
                            })
                            .collect();
                        expected_clusters.sort_by(|a, b| {
                            a["x"]
                                .as_f64()
                                .unwrap()
                                .total_cmp(&b["x"].as_f64().unwrap())
                        });
                        for ((cluster, left, right), expected) in
                            visual.into_iter().zip(expected_clusters)
                        {
                            assert_eq!(cluster, expected["segment"].as_str().unwrap(), "{id}");
                            let x = expected["x"].as_f64().unwrap();
                            let width = expected["width"].as_f64().unwrap();
                            assert!(
                                (f64::from(left) - x).abs() < 0.9,
                                "{id} {cluster} left: {left} vs {x}"
                            );
                            assert!(
                                (f64::from(right) - x - width).abs() < 0.9,
                                "{id} {cluster} right: {right} vs {}",
                                x + width
                            );
                        }
                    })
                    .unwrap();
            }
        }
    });
}
