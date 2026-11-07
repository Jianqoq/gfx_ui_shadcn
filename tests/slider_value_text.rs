//! Spoken values are independent of numeric actions, geometry and successful form entries.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        layout::StyleExt,
        prelude::*,
        semantics::{AutomationNode, AutomationSnapshot, AutomationValue, SemanticRole},
        testing::with_build_context,
    },
    slider::{
        NumberLocale, Slider, SliderEvents, SliderProps, SliderScale, SliderState, SliderValue,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

fn build(ctx: &mut BuildContext, state: &SliderState, theme: &Theme) -> Box<Slider> {
    let mut slider = Slider::build(ctx).unwrap();
    slider
        .configure(
            ctx,
            theme,
            state,
            SliderProps::default(),
            SliderEvents::default(),
        )
        .unwrap();
    slider.width(px(320.));
    slider
}
fn thumbs(snapshot: &AutomationSnapshot) -> Vec<&AutomationNode> {
    snapshot
        .nodes
        .iter()
        .filter(|node| node.role == SemanticRole::Slider)
        .collect()
}
fn range() -> SliderState {
    let state = SliderState::controlled(gfx_ui_shadcn::gfx_ui::var::State::new(
        SliderValue::Array(vec![1234.5678, 5678.1234]),
    ));
    state.scale.set(SliderScale {
        max: 10000.,
        step: 0.0001,
        ..Default::default()
    });
    state.locale.set("en-US".into());
    state
}
fn assert_source(snapshot: &AutomationSnapshot, expected: &Value, context: &str) {
    let native = thumbs(snapshot);
    let source = expected["thumbs"].as_array().unwrap();
    assert_eq!(native.len(), source.len(), "{context}");
    for (thumb, source) in native.iter().zip(source) {
        assert_eq!(
            thumb.value_text.as_deref(),
            source["text"].as_str(),
            "{context}"
        );
        assert_eq!(
            thumb.value,
            Some(AutomationValue::Number(source["now"].as_f64().unwrap())),
            "{context}: readable text replaced the raw number"
        );
    }
}

#[test]
fn actual_range_thumbs_publish_official_readable_values_beside_raw_numbers() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-value-text-browser.json")).unwrap();
    let scene = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|scene| {
            scene["name"] == "range" && scene["style"] == "nova" && scene["mode"] == "light"
        })
        .unwrap();
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![20.125, 70.875]));
        state.locale.set("en-US".into());
        let mut slider = build(ctx, &state, &Theme::default());
        let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        assert_source(
            &snapshot,
            &scene["phases"][0]["state"],
            "official default range",
        );
    });
}

#[test]
fn unformatted_values_and_live_locales_match_all_official_profiles_without_form_changes() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/slider-value-text-cases.json")).unwrap();
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-value-text-browser.json")).unwrap();
    let mut checked = 0;
    let mut errors = 0;
    for report in source["reports"].as_array().unwrap() {
        let spec = cases
            .iter()
            .find(|spec| spec["name"] == report["name"])
            .unwrap();
        // Currency/unit/explicit digit options have a separate, still-open implementation gate.
        if spec.get("format").is_some()
            && !(spec["value"]
                .as_array()
                .is_some_and(|value| value.len() == 2)
                && spec["format"]
                    .as_object()
                    .is_some_and(|format| format.is_empty()))
        {
            continue;
        }
        with_build_context(|ctx| {
            let value = if let Some(value) = spec["value"].as_f64() {
                SliderValue::Scalar(value)
            } else {
                SliderValue::Array(
                    spec["value"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|value| value.as_f64().unwrap())
                        .collect(),
                )
            };
            let state = SliderState::new(value);
            state.scale.set(SliderScale {
                min: spec["min"].as_f64().unwrap_or(0.),
                max: spec["max"].as_f64().unwrap_or(100.),
                step: spec["step"].as_f64().unwrap_or(0.001),
                ..Default::default()
            });
            let initial_locale = if let Some(locales) = spec["locale"].as_array() {
                NumberLocale::new(locales.iter().map(|tag| tag.as_str().unwrap()))
            } else {
                NumberLocale::from(spec["locale"].as_str().unwrap_or("en-US"))
            };
            state.locale.set(initial_locale.clone());
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if report["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            let mut slider = Slider::build(ctx).unwrap();
            let configured = slider.configure(
                ctx,
                &theme,
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            );
            if report["phases"][0].get("error").is_some() {
                assert!(configured.is_err(), "{}", spec["name"]);
                errors += 1;
                return;
            }
            configured.unwrap();
            slider.width(px(320.));
            let original_value = state.value();
            let original_form = slider.context().form_snapshot(Some("allocation")).unwrap();
            for (phase, locale) in [
                ("initial", initial_locale.clone()),
                (
                    "locale",
                    NumberLocale::from(if initial_locale.locales() == ["de-DE"] {
                        "ar-EG"
                    } else {
                        "de-DE"
                    }),
                ),
            ] {
                state.locale.set(locale);
                let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
                let expected = report["phases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|entry| entry["op"] == phase)
                    .unwrap();
                let label = format!(
                    "{}/{}/{}/{}",
                    report["style"], report["mode"], spec["name"], phase
                );
                assert_source(&snapshot, &expected["state"], &label);
                assert_eq!(state.value(), original_value, "{label}");
                assert_eq!(
                    slider.context().form_snapshot(Some("allocation")).unwrap(),
                    original_form,
                    "{label}: locale changed successful entries or validation"
                );
                checked += 1;
            }
        });
    }
    assert_eq!((checked, errors), (120, 4));
}

#[test]
fn language_changes_keep_thumb_identity_actions_bounds_raw_values_and_form_entries() {
    with_build_context(|ctx| {
        use std::{cell::Cell, rc::Rc};
        let state = range();
        let events = Rc::new(Cell::new(0));
        let changes = events.clone();
        let commits = events.clone();
        let mut slider = Slider::build(ctx).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents {
                    on_value_change: Some(Rc::new(move |_| {
                        changes.set(changes.get() + 1);
                        Ok(gfx_ui_shadcn::checkable::ChangeDecision::Accept)
                    })),
                    on_value_committed: Some(Rc::new(move |_| {
                        commits.set(commits.get() + 1);
                        Ok(())
                    })),
                },
            )
            .unwrap();
        slider.width(px(320.));
        slider.track_mut().width(px(275.)).height(px(9.));
        let first = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let baseline = thumbs(&first);
        let form = slider.context().form_snapshot(Some("allocation")).unwrap();
        let raw = state.value();
        for (locale, expected) in [
            ("de-DE", ["1.234,568 start range", "5.678,123 end range"]),
            (
                "fr-FR",
                ["1\u{202f}234,568 start range", "5\u{202f}678,123 end range"],
            ),
            ("ar-EG", ["١٬٢٣٤٫٥٦٨ start range", "٥٬٦٧٨٫١٢٣ end range"]),
            ("en-US", ["1,234.568 start range", "5,678.123 end range"]),
        ] {
            state.locale.set(locale.into());
            let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
            for ((node, before), text) in thumbs(&snapshot).iter().zip(&baseline).zip(expected) {
                assert_eq!(node.id, before.id);
                assert_eq!(node.bounds, before.bounds);
                assert_eq!(
                    (
                        node.value_settable,
                        node.focusable,
                        node.invokable,
                        node.clickable
                    ),
                    (
                        before.value_settable,
                        before.focusable,
                        before.invokable,
                        before.clickable
                    ),
                );
                assert_eq!(node.numeric_range, before.numeric_range);
                assert_eq!(node.value, before.value);
                assert_eq!(node.value_text.as_deref(), Some(text));
            }
            assert_eq!(state.value(), raw);
            assert_eq!(
                slider.context().form_snapshot(Some("allocation")).unwrap(),
                form
            );
            assert_eq!(ctx.tree.size(slider.track_mut().id()).unwrap(), (275., 9.));
            assert_eq!(
                events.get(),
                0,
                "formatting emitted a numeric change or commit"
            );
        }
        state.locale.set(NumberLocale::new(["zz-ZZ", "de-DE"]));
        let fallback = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        assert_eq!(
            thumbs(&fallback)[0].value_text.as_deref(),
            Some("1.234,568 start range")
        );
    });
}

#[test]
fn reconfiguration_releases_old_locale_sources_and_rejects_invalid_replacement_atomically() {
    with_build_context(|ctx| {
        let original = range();
        let replacement = range();
        replacement.locale.set("de-DE".into());
        let mut slider = build(ctx, &original, &Theme::default());
        let first = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let first_ids: Vec<_> = thumbs(&first).iter().map(|node| node.id).collect();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &replacement,
                SliderProps::default(),
                Default::default(),
            )
            .unwrap();
        original.locale.set("fr-FR".into());
        let second = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        assert_eq!(
            thumbs(&second)
                .iter()
                .map(|node| node.id)
                .collect::<Vec<_>>(),
            first_ids
        );
        assert_eq!(
            thumbs(&second)[0].value_text.as_deref(),
            Some("1.234,568 start range")
        );
        let invalid = range();
        invalid.locale.set("bad_locale".into());
        assert!(
            slider
                .configure(
                    ctx,
                    &Theme::default(),
                    &invalid,
                    SliderProps::default(),
                    Default::default()
                )
                .is_err()
        );
        replacement.locale.set("ar-EG".into());
        let third = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        assert_eq!(
            thumbs(&third)[0].value_text.as_deref(),
            Some("١٬٢٣٤٫٥٦٨ start range")
        );
    });
}

#[test]
fn leaving_a_range_clears_readable_text_and_live_signed_zeros_keep_their_own_descriptions() {
    with_build_context(|ctx| {
        let state = range();
        let mut slider = build(ctx, &state, &Theme::default());
        frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        for (value, expected) in [
            (SliderValue::Scalar(20.), [None, None]),
            (
                SliderValue::Array(vec![-0., 0.]),
                [Some("-0 start range"), Some("0 end range")],
            ),
            (
                SliderValue::Array(vec![0., -0.]),
                [Some("0 start range"), Some("-0 end range")],
            ),
        ] {
            state.set_value(value);
            let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
            let nodes = thumbs(&snapshot);
            assert_eq!(nodes.len(), 2);
            assert_eq!(
                [
                    nodes[0].value_text.as_deref(),
                    nodes[1].value_text.as_deref()
                ],
                expected
            );
        }
    });
}
