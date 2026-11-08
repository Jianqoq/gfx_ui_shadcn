//! Frozen official Base output, captured before fixing native value normalization.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/progress.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        semantics::{AutomationValue, SemanticRole},
        testing::semantic_snapshot,
        var::StateCell,
    },
    progress::{ProgressProps, ProgressReading, ProgressStatus},
    theme::Theme,
};
use serde_json::Value;
fn oracle() -> Value {
    serde_json::from_str(include_str!("fixtures/progress-reading-browser.json")).unwrap()
}
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) => Some(match s.as_str() {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            other => panic!("unexpected source number: {other}"),
        }),
        other => panic!("unexpected number: {other}"),
    }
}
fn same_number(actual: Option<f64>, expected: Option<f64>, id: &str) {
    match (actual, expected) {
        (Some(a), Some(b)) if a.is_nan() && b.is_nan() => {}
        (a, b) => assert_eq!(a, b, "{id}"),
    }
}
#[test]
fn official_progress_readings_preserve_raw_values_and_separate_fill_percentage() {
    let source = oracle();
    for row in source["profiles"][0]["rows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let reading = ProgressReading::new(
            number(&row["value"]),
            number(&row["min"]).unwrap(),
            number(&row["max"]).unwrap(),
        );
        same_number(reading.value, number(&row["value"]), id);
        same_number(reading.percent, number(&row["percent"]), id);
        let status = match row["status"].as_str().unwrap() {
            "complete" => ProgressStatus::Complete,
            "progressing" => ProgressStatus::Progressing,
            "indeterminate" => ProgressStatus::Indeterminate,
            other => panic!("unexpected status: {other}"),
        };
        assert_eq!(reading.status, status, "{id}");
        if let Some(text) = row["text"].as_str() {
            assert_eq!(reading.formatted(&"en-US".into()).unwrap(), text, "{id}");
        }
    }
}
#[test]
fn actual_progress_semantics_keep_source_values_and_readable_text_through_transitions() {
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let value = StateCell::new(None);
        let mut case = scene::Case::build(ctx).unwrap();
        let id = case.id();
        let source = oracle();
        for row in source["profiles"][0]["rows"].as_array().unwrap() {
            if row["id"] == "unnamed" {
                continue;
            }
            let input = number(&row["value"]);
            value.set(input);
            case.configure(
                ctx,
                &theme,
                &value,
                ProgressProps {
                    accessible_name: Some("Uploading"),
                    min: number(&row["min"]).unwrap(),
                    max: number(&row["max"]).unwrap(),
                    ..Default::default()
                },
                "Uploading",
                true,
            )
            .unwrap();
            let snapshot = semantic_snapshot(&mut *case, ctx, (300.0, 80.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::ProgressBar)
                .unwrap();
            assert_eq!(node.name.as_deref(), Some("Uploading"));
            if let Some(input) = input.filter(|n| n.is_finite()) {
                assert_eq!(
                    node.value,
                    Some(AutomationValue::Number(input)),
                    "{}",
                    row["id"]
                );
            } else {
                assert!(!matches!(node.value, Some(AutomationValue::Number(_))));
            }
            assert_eq!(
                node.value_text.as_deref(),
                row["value_text"].as_str(),
                "{}",
                row["id"]
            );
            assert_eq!(
                case.value.text.get_buffer().lines[0].text(),
                row["text"].as_str().unwrap()
            );
            assert_eq!(case.id(), id);
        }
    });
}
#[test]
fn source_allows_an_unnamed_progress_root_without_inventing_label_text() {
    font_context::with_fonts(|ctx| {
        let mut case = scene::Case::build(ctx).unwrap();
        case.configure(
            ctx,
            &Theme::default(),
            &StateCell::new(Some(45.0)),
            ProgressProps::default(),
            "",
            false,
        )
        .unwrap();
        let snapshot = semantic_snapshot(&mut *case, ctx, (300.0, 80.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::ProgressBar)
            .unwrap();
        assert!(node.name.as_deref().is_none_or(str::is_empty));
        assert_eq!(node.value_text.as_deref(), Some("45%"));
        assert!(!case.label.is_visible());
    });
}
#[test]
fn official_progress_reading_inputs_and_behavior_sources_remain_hash_pinned() {
    use sha2::{Digest, Sha256};
    let parts: Value =
        serde_json::from_str(include_str!("fixtures/progress-parts-browser.json")).unwrap();
    for source in [oracle(), parts] {
        for (relative, expected) in source["sources"].as_object().unwrap() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
            assert_eq!(
                format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
                expected.as_str().unwrap(),
                "{relative}"
            );
        }
    }
}

#[test]
fn native_indicator_narrows_the_ratio_after_dividing_and_never_publishes_infinite_dimensions() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::{Dimension, Style};
    font_context::with_fonts(|ctx| {
        let value = StateCell::new(Some(1e38));
        let mut case = scene::Case::build(ctx).unwrap();
        case.configure(
            ctx,
            &Theme::default(),
            &value,
            ProgressProps {
                max: 1.,
                ..Default::default()
            },
            "",
            false,
        )
        .unwrap();
        // Inspect the real declaration before layout. Official Taffy can independently
        // overflow when multiplying astronomical but finite ratios by the host width.
        let projected: Style<String> = case.progress.indicator.root.style().clone().into();
        assert_eq!(projected.size.width, Dimension::percent(1e38));
        value.set(Some(1e100));
        let projected: Style<String> = case.progress.indicator.root.style().clone().into();
        assert_eq!(projected.size.width, Dimension::auto());
    });
}
