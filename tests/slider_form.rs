//! Actual native Slider/Form projection, independently compared with the pinned browser inputs.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    direction::Direction,
    form::{FieldProps, Form, FormControl, ValidationError},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    slider::*,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
#[path = "../src/slider/fixtures.rs"]
mod fixtures;
#[component(hierarchy:root {primary other slider})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    primary: Form,
    #[child]
    other: Form,
    #[child]
    slider: Slider,
}
fn setup(ctx: &mut BuildContext, state: &SliderState) -> Box<Scene> {
    let mut scene = Scene::build(ctx).unwrap();
    scene.root.width(pct(100.)).height(pct(100.));
    scene
        .slider
        .configure(
            ctx,
            &Theme::default(),
            state,
            SliderProps::default(),
            SliderEvents::default(),
        )
        .unwrap();
    scene.slider.width(px(320.));
    scene
}
#[test]
fn actual_native_forms_match_all_34_official_initial_scenes_without_changing_raw_values() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/slider-form-cases.json")).unwrap();
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-form-browser.json")).unwrap();
    let mut checked = 0;
    for report in source["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let spec = cases.iter().find(|c| c["name"] == report["name"]).unwrap();
            let (state, events, log, _) = fixtures::fixture(spec);
            let mut scene = setup(ctx, &state);
            scene
                .slider
                .configure(
                    ctx,
                    &Theme::new(
                        Mode::Light,
                        if report["style"] == "vega" {
                            Style::Vega
                        } else {
                            Style::Nova
                        },
                    ),
                    &state,
                    SliderProps::default(),
                    events,
                )
                .unwrap();
            let name = spec["fieldName"].as_str().unwrap_or("risk");
            scene
                .primary
                .context()
                .bind(ctx, scene.slider.as_ref(), FieldProps { name: Some(name) })
                .unwrap();
            settled_semantic_snapshot(scene.as_mut(), ctx, (600., 400.)).unwrap();
            let before = state.value();
            let actual = scene.slider.context().form_snapshot(Some(name)).unwrap();
            let expected = &report["phases"][0]["state"];
            let values: Vec<_> = expected["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["value"].as_str().unwrap().to_owned())
                .collect();
            assert_eq!(actual.input_values, values, "{}", report["name"]);
            assert_eq!(
                serde_json::to_value(scene.primary.context().data(ctx).unwrap().entries).unwrap(),
                expected["forms"]["primary"]["entries"]
            );
            assert_eq!(
                scene.primary.context().check_validity(ctx).unwrap(),
                expected["forms"]["primary"]["valid"].as_bool().unwrap()
            );
            assert!(scene.other.context().data(ctx).unwrap().entries.is_empty());
            assert_eq!(state.value(), before);
            assert!(log.borrow().is_empty());
            checked += 1;
        });
    }
    assert_eq!(checked, 34);
}
#[test]
fn live_bindings_follow_names_owners_constraints_and_reconfiguration() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Scalar(35.));
        let mut scene = setup(ctx, &state);
        let primary = scene.primary.context();
        let other = scene.other.context();
        primary
            .bind(
                ctx,
                scene.slider.as_ref(),
                FieldProps { name: Some("risk") },
            )
            .unwrap();
        assert_eq!(
            primary.data(ctx).unwrap().entries,
            [("risk".into(), "35".into()), ("risk".into(), "35".into())]
        );
        state.set_value(SliderValue::Scalar(42.));
        other
            .bind(
                ctx,
                scene.slider.as_ref(),
                FieldProps {
                    name: Some("changed"),
                },
            )
            .unwrap();
        assert!(primary.data(ctx).unwrap().entries.is_empty());
        assert_eq!(
            other.data(ctx).unwrap().entries,
            [
                ("changed".into(), "42".into()),
                ("changed".into(), "42".into())
            ]
        );
        let next = SliderState::new(SliderValue::Array(vec![0.04, 0.26]));
        next.scale.set(SliderScale {
            min: 0.,
            max: 1.,
            step: 0.1,
            ..SliderScale::default()
        });
        scene
            .slider
            .configure(
                ctx,
                &Theme::default(),
                &next,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        assert_eq!(
            other.data(ctx).unwrap().entries,
            [
                ("changed".into(), "0".into()),
                ("changed".into(), "0.3".into())
            ]
        );
        next.disabled.set(true);
        assert!(other.data(ctx).unwrap().entries.is_empty());
        assert!(other.check_validity(ctx).unwrap());
        next.disabled.set(false);
        other
            .bind(ctx, scene.slider.as_ref(), FieldProps { name: Some("") })
            .unwrap();
        assert!(other.data(ctx).unwrap().entries.is_empty());
        next.scale.set(SliderScale {
            step: 0.,
            ..next.scale.get_val()
        });
        assert!(
            other.data(ctx).is_err(),
            "invalid properties cannot reuse stale successful entries"
        );
    });
}
#[test]
fn browser_serialization_constraints_are_reported_and_disabled_inputs_do_not_validate() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![-5.983905363058616e-301]));
        state.scale.set(SliderScale {
            min: -1.8367980606853962e-301,
            max: 1.422725399862975e-299,
            step: 5.486813618093729e-300,
            ..SliderScale::default()
        });
        let mut scene = setup(ctx, &state);
        let owner = scene.primary.context();
        owner
            .bind(ctx, scene.slider.as_ref(), FieldProps::default())
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (600., 400.)).unwrap();
        let snapshot = scene.slider.context().form_snapshot(None).unwrap();
        assert_eq!(snapshot.input_values, ["-1.8367980606854e-301"]);
        assert_eq!(snapshot.error, Some(ValidationError::RangeUnderflow));
        assert_eq!(snapshot.invalid_thumb, Some(0));
        assert!(!owner.check_validity(ctx).unwrap());
        state.disabled.set(true);
        let snapshot = scene.slider.context().form_snapshot(Some("risk")).unwrap();
        assert!(!snapshot.will_validate);
        assert!(snapshot.valid());
        assert!(owner.check_validity(ctx).unwrap());
    });
}
#[test]
fn unconfigured_foreign_and_retired_controls_cannot_be_bound_or_read() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![20., 70.]));
        let scene = setup(ctx, &state);
        let unconfigured = Slider::build(ctx).unwrap();
        assert!(unconfigured.form_control(ctx).is_err());
        with_build_context(|other| assert!(scene.slider.form_control(other).is_err()));
        let owner = scene.primary.context();
        owner
            .bind(
                ctx,
                scene.slider.as_ref(),
                FieldProps { name: Some("risk") },
            )
            .unwrap();
        let control = scene.slider.context();
        ctx.remove(scene.slider.id()).unwrap();
        assert!(control.form_snapshot(Some("risk")).is_err());
        assert!(owner.data(ctx).unwrap().entries.is_empty());
    });
}
