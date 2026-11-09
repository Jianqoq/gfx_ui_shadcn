//! Actual native Slider values must use the official format options, not just default decimals.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::px,
        semantics::{AutomationValue, SemanticRole},
        testing::with_build_context,
    },
    slider::{
        NumberFormatOptions, NumberStyle, NumberUnitDisplay, Slider, SliderEvents, SliderProps,
        SliderState, SliderValue,
    },
    theme::Theme,
};
#[test]
fn initial_explicit_formats_apply_to_range_scalar_and_multiple_thumb_values() {
    with_build_context(|ctx| {
        for (value, options, expected) in [
            (
                SliderValue::Array(vec![20.125, 70.875]),
                NumberFormatOptions {
                    style: NumberStyle::Currency,
                    currency: Some("USD".into()),
                    ..Default::default()
                },
                vec!["$20.13 start range", "$70.88 end range"],
            ),
            (
                SliderValue::Scalar(35.125),
                NumberFormatOptions::default(),
                vec!["35.125", "35.125"],
            ),
            (
                SliderValue::Array(vec![10., 45., 85.]),
                NumberFormatOptions {
                    style: NumberStyle::Unit,
                    unit: Some("meter".into()),
                    unit_display: NumberUnitDisplay::Long,
                    ..Default::default()
                },
                vec!["10 meters", "45 meters", "85 meters"],
            ),
        ] {
            let state = SliderState::new(value);
            state.locale.set("en-US".into());
            state.format.set(Some(options));
            let mut slider = Slider::build(ctx).unwrap();
            slider
                .configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    SliderProps::default(),
                    SliderEvents::default(),
                )
                .unwrap();
            slider.width(px(320.));
            let raw = state.value();
            let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
            let nodes: Vec<_> = snapshot
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Slider)
                .collect();
            assert_eq!(
                nodes
                    .iter()
                    .map(|n| n.value_text.as_deref())
                    .collect::<Vec<_>>(),
                expected.iter().copied().map(Some).collect::<Vec<_>>()
            );
            assert_eq!(state.value(), raw);
            assert!(
                nodes
                    .iter()
                    .all(|n| matches!(n.value, Some(AutomationValue::Number(_))))
            );
        }
    });
}

#[path = "support/slider_format.rs"]
mod oracle;
use gfx_ui_shadcn::{slider::*, style::Style, theme::Mode};
use serde_json::Value;

#[test]
fn all_official_format_scenes_match_native_values_forms_and_live_publications() {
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
        with_build_context(|ctx| {
            let state = oracle::state(spec);
            let initial_locale = oracle::locale(spec);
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
            let changes = std::rc::Rc::new(std::cell::Cell::new(0));
            let changed = changes.clone();
            let committed = changes.clone();
            let configured = slider.configure(
                ctx,
                &theme,
                &state,
                SliderProps::default(),
                SliderEvents {
                    on_value_change: Some(std::rc::Rc::new(move |_| {
                        changed.set(changed.get() + 1);
                        Ok(gfx_ui_shadcn::checkable::ChangeDecision::Accept)
                    })),
                    on_value_committed: Some(std::rc::Rc::new(move |_| {
                        committed.set(committed.get() + 1);
                        Ok(())
                    })),
                },
            );
            if report["phases"][0].get("error").is_some() {
                assert!(configured.is_err(), "{}", spec["name"]);
                errors += 1;
                return;
            }
            configured.unwrap();
            slider.width(px(320.));
            if state.orientation.get_val() == SliderOrientation::Vertical {
                slider.width(px(32.)).height(px(128.));
            }
            let baseline = frames::idle(slider.as_mut(), ctx, (400., 240.)).unwrap();
            let original: Vec<_> = baseline
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Slider)
                .collect();
            for phase in report["phases"].as_array().unwrap() {
                let op = phase["op"].as_str().unwrap();
                oracle::action(&state, &initial_locale, op);
                let label = format!(
                    "{}/{}/{}/{op}",
                    report["style"], report["mode"], spec["name"]
                );
                let snapshot = frames::idle(slider.as_mut(), ctx, (400., 240.));
                if phase.get("error").is_some() {
                    assert!(
                        snapshot.is_err(),
                        "{label}: source rejected this publication"
                    );
                    errors += 1;
                    break;
                }
                let snapshot = snapshot.unwrap_or_else(|err| panic!("{label}: {err:#}"));
                let expected = &phase["state"];
                let nodes: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Slider)
                    .collect();
                let thumbs = expected["thumbs"].as_array().unwrap();
                assert_eq!(nodes.len(), thumbs.len(), "{label}");
                for ((node, source), before) in nodes.iter().zip(thumbs).zip(&original) {
                    assert_eq!(
                        node.value_text.as_deref(),
                        source["text"].as_str(),
                        "{label}"
                    );
                    assert_eq!(
                        node.value,
                        Some(AutomationValue::Number(source["now"].as_f64().unwrap())),
                        "{label}"
                    );
                    assert_eq!(node.id, before.id, "{label}: formatting remounted an input");
                    assert_eq!(
                        node.numeric_range, before.numeric_range,
                        "{label}: formatting changed numeric limits"
                    );
                    assert_eq!(
                        node.value_settable,
                        !source["disabled"].as_bool().unwrap(),
                        "{label}"
                    );
                    if op != "values" {
                        assert_eq!(
                            node.bounds, before.bounds,
                            "{label}: formatting changed layout"
                        );
                    }
                }
                assert_eq!(
                    serde_json::to_value(oracle::bits(&state.value().unwrap())).unwrap(),
                    expected["value_bits"],
                    "{label}: raw IEEE-754 bits"
                );
                assert_eq!(
                    serde_json::to_value(
                        slider
                            .context()
                            .form_snapshot(Some("allocation"))
                            .unwrap()
                            .entries
                    )
                    .unwrap(),
                    expected["entries"],
                    "{label}: successful numeric entries"
                );
                // Stable frames must not advance the format reference a second time.
                let stable = frames::idle(slider.as_mut(), ctx, (400., 240.)).unwrap();
                assert_eq!(
                    nodes.iter().map(|n| &n.value_text).collect::<Vec<_>>(),
                    stable
                        .nodes
                        .iter()
                        .filter(|n| n.role == SemanticRole::Slider)
                        .map(|n| &n.value_text)
                        .collect::<Vec<_>>(),
                    "{label}: frame-dependent formatting"
                );
                assert_eq!(changes.get(), 0, "{label}: formatting emitted value events");
                checked += 1;
            }
        });
    }
    assert_eq!((checked, errors), (1004, 24));
}

#[test]
fn retained_uncontrolled_thumbs_share_index_zero_after_values_shrink_to_one() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![10., 80.]));
        state.locale.set("en-US".into());
        state.format.set(Some(NumberFormatOptions::default()));
        let mut slider = Slider::build(ctx).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        slider.width(px(320.));
        frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        state.set_value(SliderValue::Array(vec![25.]));
        let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let nodes: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .collect();
        assert_eq!(nodes.len(), 2);
        for node in nodes {
            assert_eq!(node.value, Some(AutomationValue::Number(25.)));
            assert_eq!(node.value_text.as_deref(), Some("25"));
        }
    });
}

#[test]
fn reconfiguration_validates_options_before_replacing_sources_and_subscriptions() {
    with_build_context(|ctx| {
        let original = SliderState::new(SliderValue::Array(vec![20., 70.]));
        original.locale.set("en-US".into());
        original.format.set(Some(NumberFormatOptions {
            style: NumberStyle::Currency,
            currency: Some("USD".into()),
            ..Default::default()
        }));
        let replacement = SliderState::new(SliderValue::Array(vec![0.2, 0.7]));
        replacement.locale.set("en-US".into());
        replacement.format.set(Some(NumberFormatOptions {
            style: NumberStyle::Percent,
            ..Default::default()
        }));
        let mut slider = Slider::build(ctx).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &original,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        slider.width(px(320.));
        let before = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let ids: Vec<_> = before
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| n.id)
            .collect();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &replacement,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        original.format.set(Some(NumberFormatOptions {
            style: NumberStyle::Unit,
            unit: Some("bad-unit".into()),
            ..Default::default()
        }));
        let after = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let nodes: Vec<_> = after
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .collect();
        assert_eq!(nodes.iter().map(|n| n.id).collect::<Vec<_>>(), ids);
        assert_eq!(nodes[0].value_text.as_deref(), Some("20% start range"));
        let invalid = SliderState::new(SliderValue::Array(vec![0.4, 0.8]));
        invalid.format.set(original.format.get_ref().clone());
        assert!(
            slider
                .configure(
                    ctx,
                    &Theme::default(),
                    &invalid,
                    SliderProps::default(),
                    SliderEvents::default()
                )
                .is_err()
        );
        replacement.locale.set("de-DE".into());
        let final_state = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        assert_eq!(
            final_state
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Slider)
                .unwrap()
                .value_text
                .as_deref(),
            Some("20\u{a0}% start range")
        );
        assert_eq!(
            replacement.value(),
            Some(SliderValue::Array(vec![0.2, 0.7]))
        );
    });
}

#[test]
fn rejected_live_readings_do_not_commit_options_on_a_failed_frame() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![20., 70.]));
        state.locale.set("en-US".into());
        let mut slider = Slider::build(ctx).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        let context = slider.context();
        // The first publication still reads the previous valid options, then commits invalid ones.
        state.format.set(Some(NumberFormatOptions {
            style: NumberStyle::Currency,
            ..Default::default()
        }));
        context.snapshot().unwrap();
        state.format.set(None);
        assert!(context.snapshot().is_err());
        assert!(
            context.snapshot().is_err(),
            "a render retry must not commit an effect from the failed reading"
        );
        slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        assert_eq!(context.snapshot().unwrap().values, [20., 70.]);
    });
}
