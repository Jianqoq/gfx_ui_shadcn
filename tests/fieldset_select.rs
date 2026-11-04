//! NativeSelect's authored property, inherited input availability and selectedness are distinct.
#[path = "../examples/support/fieldset_select_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use fixture::{Case as Scene, Readings};
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        var::StateCell,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::{Value, json};
fn scene(
    ctx: &mut BuildContext,
    theme: Theme,
    spec: Value,
    own: StateCell<bool>,
    inner: StateCell<bool>,
    outer: StateCell<bool>,
) -> (Box<Scene>, Readings) {
    let mut scene = Scene::build(ctx).unwrap();
    scene.fixture.own = own;
    scene.fixture.inner = inner;
    scene.fixture.outer = outer;
    scene.configure(ctx, &theme, &spec).unwrap();
    frames::idle(scene.as_mut(), ctx, (600., 600.)).unwrap();
    assert_eq!(scene.fixture.controls.borrow().len(), 2);
    let controls = scene.fixture.controls.clone();
    (scene, controls)
}
#[test]
fn native_select_fieldset_source_fixture_is_complete_and_hash_verified() {
    use sha2::{Digest, Sha256};
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/fieldset-select-browser.json")).unwrap();
    let reports = fixture["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 24);
    assert_eq!(
        reports
            .iter()
            .map(|r| r["phases"].as_array().unwrap().len())
            .sum::<usize>(),
        312
    );
    for (path, expected) in fixture["sources"].as_object().unwrap() {
        let content =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(content)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
}
#[test]
fn native_select_matches_official_nested_fieldsets_form_constraints_setters_and_reset() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/fieldset-select-browser.json")).unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/fieldset-select-cases.json")).unwrap();
    for report in fixture["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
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
            let spec = cases
                .iter()
                .find(|s| s["name"] == report["name"])
                .unwrap()
                .clone();
            let own = StateCell::new(false);
            let inner = StateCell::new(false);
            let outer = StateCell::new(false);
            let (mut scene, controls) =
                scene(ctx, theme, spec, own.clone(), inner.clone(), outer.clone());
            for phase in report["phases"].as_array().unwrap() {
                let state = &phase["state"];
                own.set_if_changed(state["state"]["own"].as_bool().unwrap());
                inner.set_if_changed(state["state"]["inner"].as_bool().unwrap());
                outer.set_if_changed(state["state"]["outer"].as_bool().unwrap());
                for reading in controls.borrow().iter() {
                    match phase["op"].as_str().unwrap() {
                        "clear-disabled" => reading.control.set_selected_index(None).unwrap(),
                        "restore" => reading.control.set_selected_index(Some(2)).unwrap(),
                        "disabled-option" => reading.control.set_selected_index(Some(3)).unwrap(),
                        "placeholder" => reading.control.set_selected_index(Some(0)).unwrap(),
                        "reset" => reading.control.reset().unwrap(),
                        _ => {}
                    }
                }
                frames::idle(scene.as_mut(), ctx, (600., 600.)).unwrap();
                let owner = scene.form.context();
                assert_eq!(
                    json!(owner.data(ctx).unwrap().entries),
                    state["form"]["entries"],
                    "{}/{} FormData",
                    report["name"],
                    phase["op"]
                );
                assert_eq!(
                    json!(owner.check_validity(ctx).unwrap()),
                    state["form"]["valid"],
                    "{}/{} form validity",
                    report["name"],
                    phase["op"]
                );
                for reading in controls.borrow().iter() {
                    let expected = state["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c["name"] == reading.name)
                        .unwrap();
                    let snapshot = reading.control.snapshot().unwrap();
                    let form = reading.control.form_snapshot(Some(reading.name)).unwrap();
                    assert_eq!(json!(snapshot.value), expected["value"]);
                    assert_eq!(
                        json!(snapshot.selected_index.map_or(-1, |i| i as i64)),
                        expected["index"]
                    );
                    assert_eq!(json!(snapshot.selected_values), expected["values"]);
                    assert_eq!(
                        json!(form.will_validate),
                        expected["willValidate"],
                        "{} {}",
                        phase["op"],
                        reading.name
                    );
                    assert_eq!(json!(form.value_missing), expected["valueMissing"]);
                    assert_eq!(json!(form.valid), expected["valid"]);
                    assert_eq!(
                        json!((reading.disabled)()),
                        expected["effectiveDisabled"],
                        "{} {}",
                        phase["op"],
                        reading.name
                    );
                    assert_eq!(
                        json!(reading.control.state().unwrap().disabled.get_val()),
                        expected["disabled"],
                        "Inherited disability must not replace the caller's native property"
                    );
                }
            }
        });
    }
}
#[test]
fn inherited_select_disability_updates_form_state_before_a_frame_without_changing_selectedness() {
    with_build_context(|ctx| {
        let own = StateCell::new(false);
        let inner = StateCell::new(false);
        let outer = StateCell::new(false);
        let spec = json!({"multiple":false,"required":true,"value":""});
        let (scene, controls) = scene(
            ctx,
            Theme::default(),
            spec,
            own.clone(),
            inner.clone(),
            outer.clone(),
        );
        let owner = scene.form.context();
        assert!(!owner.check_validity(ctx).unwrap());
        inner.set(true);
        assert_eq!(
            owner.data(ctx).unwrap().entries.len(),
            1,
            "Only the first legend must remain successful"
        );
        outer.set(true);
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        assert!(owner.check_validity(ctx).unwrap());
        for reading in controls.borrow().iter() {
            let form = reading.control.form_snapshot(Some(reading.name)).unwrap();
            assert!(!form.will_validate);
            assert!(form.value_missing);
            assert!(
                !form.valid,
                "Barred validation does not erase the native select's missing value"
            );
            assert!(!reading.control.state().unwrap().disabled.get_val());
            reading.control.set_value("b").unwrap();
            assert_eq!(reading.control.snapshot().unwrap().value, "b");
            assert!(
                reading
                    .control
                    .form_snapshot(Some(reading.name))
                    .unwrap()
                    .entries
                    .is_empty()
            );
        }
        inner.set(false);
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        outer.set(false);
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("legend".into(), "b".into()), ("body".into(), "b".into())]
        );
        assert!(owner.check_validity(ctx).unwrap());
    });
}
