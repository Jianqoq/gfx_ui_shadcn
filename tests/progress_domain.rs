//! Frozen official raw-domain and default aria-helper behavior; platform ranges remain optional.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationValue, SemanticRole},
        var::StateCell,
    },
    progress::{Progress, ProgressProps, ProgressReading, ProgressStatus},
    theme::Theme,
};
use serde_json::Value;
fn oracle() -> Value {
    serde_json::from_str(include_str!("fixtures/progress-domain-browser.json")).unwrap()
}
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) => Some(match s.as_str() {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.,
            other => panic!("unexpected source number: {other}"),
        }),
        other => panic!("unexpected source value: {other}"),
    }
}
fn same(actual: Option<f64>, expected: Option<f64>, id: &str) {
    match (actual, expected) {
        (Some(a), Some(b)) if a.is_nan() && b.is_nan() => {}
        (Some(a), Some(b)) => assert_eq!(a.to_bits(), b.to_bits(), "{id}"),
        (a, b) => assert_eq!(a, b, "{id}"),
    }
}
fn status(value: &Value) -> ProgressStatus {
    match value.as_str().unwrap() {
        "progressing" => ProgressStatus::Progressing,
        "complete" => ProgressStatus::Complete,
        "indeterminate" => ProgressStatus::Indeterminate,
        other => panic!("{other}"),
    }
}
#[test]
fn authored_progress_domains_match_official_readings_without_native_range_validation() {
    let source = oracle();
    for row in source["profiles"][0]["rows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let reading = ProgressReading::new(
            number(&row["value"]),
            number(&row["min"]).unwrap(),
            number(&row["max"]).unwrap(),
        );
        same(reading.value, number(&row["value"]), id);
        same(Some(reading.min), number(&row["min"]), id);
        same(Some(reading.max), number(&row["max"]), id);
        same(reading.percent, number(&row["percent"]), id);
        assert_eq!(reading.status, status(&row["status"]), "{id}");
        assert_eq!(
            reading.formatted(&"en-US".into()).unwrap(),
            row["text"].as_str().unwrap(),
            "{id}"
        );
    }
}
#[test]
fn raw_domain_reconfiguration_updates_live_parts_and_clears_unrepresentable_native_ranges() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let value = StateCell::new(None);
        let mut root = Progress::build(ctx).unwrap();
        let owner = root.id();
        let source = oracle();
        for row in source["profiles"][0]["rows"].as_array().unwrap() {
            let min = number(&row["min"]).unwrap();
            let max = number(&row["max"]).unwrap();
            value.set(number(&row["value"]));
            root.configure(
                ctx,
                &theme,
                &value,
                ProgressProps {
                    min,
                    max,
                    ..Default::default()
                },
            )
            .unwrap();
            let snapshot = frames::idle(root.as_mut(), ctx, (300., 80.)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ProgressBar)
                .unwrap();
            assert_eq!(root.id(), owner);
            assert_eq!(node.value_text.as_deref(), row["value_text"].as_str());
            assert_eq!(root.reading().get_val().status, status(&row["status"]));
            let expected = number(&row["value"])
                .filter(|v| v.is_finite())
                .map(AutomationValue::Number);
            assert_eq!(node.value, expected, "{}", row["id"]);
            if min.is_finite() && max.is_finite() && min <= max {
                let range = node.numeric_range.unwrap();
                assert_eq!(range.min().to_bits(), min.to_bits());
                assert_eq!(range.max().to_bits(), max.to_bits());
            } else {
                assert!(
                    node.numeric_range.is_none(),
                    "stale native range for {}",
                    row["id"]
                );
            }
        }
    });
}
#[test]
fn empty_native_formatting_uses_the_pinned_default_aria_fallback() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let input = StateCell::new(None);
        let mut root = Progress::build(ctx).unwrap();
        for row in oracle()["fallback"].as_array().unwrap() {
            input.set(number(&row["value"]));
            let formatted = row["formatted"].as_str().unwrap().to_owned();
            root.configure(
                ctx,
                &theme,
                &input,
                ProgressProps {
                    formatter: Some(std::rc::Rc::new(move |_| formatted.clone())),
                    ..Default::default()
                },
            )
            .unwrap();
            let snapshot = frames::idle(root.as_mut(), ctx, (300., 80.)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ProgressBar)
                .unwrap();
            assert_eq!(
                node.value_text.as_deref(),
                row["expected"].as_str(),
                "{row}"
            );
        }
    });
}
#[test]
fn explicit_empty_aria_text_and_custom_aria_formatter_keep_precedence() {
    fonts::with_fonts(|ctx| {
        let mut root = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let input = StateCell::new(Some(40.));
        for props in [
            ProgressProps {
                aria_formatter: Some(std::rc::Rc::new(|_, _| String::new())),
                ..Default::default()
            },
            ProgressProps {
                value_text: Some(""),
                ..Default::default()
            },
        ] {
            root.configure(ctx, &theme, &input, props).unwrap();
            let snapshot = frames::idle(root.as_mut(), ctx, (300., 80.)).unwrap();
            assert_eq!(
                snapshot
                    .nodes
                    .iter()
                    .find(|n| n.role == SemanticRole::ProgressBar)
                    .unwrap()
                    .value_text
                    .as_deref(),
                Some("")
            );
        }
    });
}
#[test]
fn progress_domain_oracle_inputs_are_the_frozen_official_sources() {
    use sha2::{Digest, Sha256};
    let source = oracle();
    for (path, expected) in source["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
            expected.as_str().unwrap()
        );
    }
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {value})]
struct DomainValue {
    #[child]
    root: Progress,
    #[child]
    value: gfx_ui_shadcn::progress::ProgressValue,
}
#[test]
fn domain_only_updates_preserve_signed_zero_and_notify_existing_context_consumers() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let input = StateCell::new(Some(40.));
        let mut case = DomainValue::build(ctx).unwrap();
        case.root
            .configure(ctx, &theme, &input, ProgressProps::default())
            .unwrap();
        case.value
            .configure(
                ctx,
                &theme,
                gfx_ui_shadcn::progress::ProgressValueProps {
                    formatter: Some(std::rc::Rc::new(|display| {
                        if display.reading.min.is_sign_negative() {
                            "negative bound".into()
                        } else {
                            "positive bound".into()
                        }
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(case.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            case.value.text.get_buffer().lines[0].text(),
            "positive bound"
        );
        let owner = case.value.id();
        case.root
            .configure(
                ctx,
                &theme,
                &input,
                ProgressProps {
                    min: -0.,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(case.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(case.value.id(), owner);
        assert_eq!(
            case.value.text.get_buffer().lines[0].text(),
            "negative bound"
        );
        assert_eq!(
            case.root.reading().get_val().min.to_bits(),
            (-0f64).to_bits()
        );
    });
}
