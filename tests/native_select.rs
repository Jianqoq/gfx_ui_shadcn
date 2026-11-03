//! Actual Rust parts, independent of the pure HTML-selection model tests.
#[path = "../examples/support/native_select_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::DynChildren, semantics::AutomationValue,
        testing::with_build_context,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;
#[test]
fn actual_native_parts_match_every_initial_browser_value_identity_and_form_projection() {
    let cases: Value =
        serde_json::from_str(include_str!("fixtures/native-select-cases.json")).unwrap();
    let oracle: Value =
        serde_json::from_str(include_str!("fixtures/native-select-browser.json")).unwrap();
    for spec in cases.as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut scene = fixture::Case::build(ctx).unwrap();
            scene
                .configure(ctx, &Theme::new(Mode::Light, Style::Nova), spec)
                .unwrap();
            let result = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
            let native = result.unique_node_by_automation_id("case").unwrap();
            let Some(AutomationValue::Text(data)) = &native.value else {
                panic!("missing native reading")
            };
            let data: Value = serde_json::from_str(data).unwrap();
            let reference = oracle["reports"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["name"] == spec["name"] && r["style"] == "nova" && r["mode"] == "light")
                .unwrap();
            let expected = &reference["phases"][0]["state"];
            assert_eq!(
                result.unique_node_by_automation_id("select").unwrap().role,
                if spec["multiple"] == true {
                    gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::ListBox
                } else {
                    gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::ComboBox
                }
            );
            assert_eq!(
                result
                    .nodes
                    .iter()
                    .filter(|n| n.role == gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::ListBox)
                    .count(),
                usize::from(spec["multiple"] == true),
                "{} must use the ListBox role only for the inline multiple-select owner",
                spec["name"]
            );
            let width = result
                .unique_node_by_automation_id("select")
                .unwrap()
                .bounds
                .width;
            assert!(
                (f64::from(width) - expected["wrapper"]["box"]["width"].as_f64().unwrap()).abs()
                    < 0.03,
                "{} intrinsic width: native {width}, browser {}",
                spec["name"],
                expected["wrapper"]["box"]["width"]
            );
            for field in [
                "value",
                "index",
                "entries",
                "valueMissing",
                "valid",
                "willValidate",
            ] {
                assert_eq!(data[field], expected[field], "{} {field}", spec["name"]);
            }
            assert_eq!(data["events"], serde_json::json!([]));
        });
    }
}
#[test]
fn retired_native_root_rejects_a_retained_context() {
    let retained = with_build_context(|ctx| {
        let root = gfx_ui_shadcn::native_select::NativeSelect::<DynChildren>::build(ctx).unwrap();
        root.context()
    });
    assert!(retained.snapshot().is_err());
    assert!(retained.set_value("a").is_err());
}

#[test]
fn actual_form_checks_will_validate_separately_from_disabled_required_validity() {
    use gfx_ui_shadcn::{
        form::{FieldProps, Form, FormEvents, FormProps},
        gfx_ui::macros::component,
        native_select::{NativeSelect, NativeSelectEvents, NativeSelectProps, NativeSelectState},
    };
    #[component(hierarchy:root {form {select}})]
    struct FormScene {
        #[child]
        root: DynChildren,
        #[child]
        form: Form,
        #[child]
        select: NativeSelect,
    }
    with_build_context(|ctx| {
        let mut scene = FormScene::build(ctx).unwrap();
        let state = NativeSelectState::default();
        state.required.set(true);
        state.disabled.set(true);
        scene
            .form
            .configure(ctx, FormProps::default(), FormEvents::default())
            .unwrap();
        scene
            .select
            .configure(
                ctx,
                &Theme::default(),
                &state,
                NativeSelectProps::default(),
                NativeSelectEvents::default(),
            )
            .unwrap();
        let form = scene.form.context();
        form.bind(
            ctx,
            scene.select.as_ref(),
            FieldProps {
                name: Some("fruit"),
            },
        )
        .unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert!(
            scene
                .select
                .context()
                .form_snapshot(Some("fruit"))
                .unwrap()
                .value_missing
        );
        assert!(
            form.check_validity(ctx).unwrap(),
            "disabled native controls are barred from form validation"
        );
        state.disabled.set(false);
        assert!(!form.check_validity(ctx).unwrap());
        assert!(form.data(ctx).unwrap().entries.is_empty());
    });
}
