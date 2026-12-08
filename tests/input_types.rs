#[path = "support/context.rs"]
mod font_context;

use gfx_ui_shadcn::{
    form::{FieldProps, Form},
    gfx_ui::{build::Widget, macros::component, testing::settled_semantic_snapshot},
    input::{Input, InputProps, InputState, InputType},
    theme::Theme,
};
use serde_json::Value;

#[component(hierarchy:form {input})]
struct Scene {
    #[child]
    form: Form,
    #[child]
    input: Input,
}

#[test]
fn typed_input_matches_the_official_assignment_and_form_matrix() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/input-types-browser.json")).unwrap();
    let mut compared = 0;
    let mut browser_parser_differences = Vec::new();
    for profile in fixture["reports"].as_array().unwrap() {
        let kind = match profile["kind"].as_str().unwrap() {
            "email" => InputType::Email { multiple: false },
            "emails" => InputType::Email { multiple: true },
            "tel" => InputType::Telephone,
            "url" => InputType::Url,
            invalid => panic!("Unknown Input type {invalid}"),
        };
        let availability = profile["availability"].as_str().unwrap();
        font_context::with_fonts(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let state = InputState::default();
            state.required.set(availability != "optional");
            state.read_only.set(availability == "readonly");
            state.disabled.set(availability == "disabled");
            scene
                .input
                .configure_typed(
                    ctx,
                    &Theme::default(),
                    &state,
                    InputProps {
                        accessible_name: "Input",
                        ..Default::default()
                    },
                    Default::default(),
                    kind,
                )
                .unwrap();
            scene.input.automation_id("input");
            let owner = scene.form.context();
            owner
                .bind(
                    ctx,
                    scene.input.as_ref(),
                    FieldProps {
                        name: Some("input"),
                    },
                )
                .unwrap();
            for expected in profile["entries"].as_array().unwrap() {
                let source = expected["source"].as_str().unwrap();
                state.value.set(source.to_owned());
                let entries: Vec<(String, String)> =
                    serde_json::from_value(expected["entries"].clone()).unwrap();
                assert_eq!(
                    owner.data(ctx).unwrap().entries,
                    entries,
                    "{kind:?} {availability}: {source:?}",
                );
                let reference = expected["valid"].as_bool().unwrap();
                let native = owner.check_validity(ctx).unwrap();
                if native != reference {
                    assert_eq!(kind, InputType::Url);
                    assert!(reference && !native);
                    browser_parser_differences.push((availability, source));
                }
                let view = settled_semantic_snapshot(scene.as_mut(), ctx, (280., 96.)).unwrap();
                let field = view.unique_node_by_automation_id("input").unwrap();
                assert_eq!(
                    scene.input.root.text.get_buffer().lines[0].text(),
                    expected["display"].as_str().unwrap()
                );
                assert_eq!(field.disabled, state.disabled.get_val());
                compared += 1;
            }
        });
    }
    assert_eq!(compared, 188);
    // Chromium accepts this ASCII-space hostname. The native WHATWG URL parser rejects it.
    assert_eq!(
        browser_parser_differences,
        [
            ("optional", "https://exa mple.com"),
            ("required", "https://exa mple.com"),
        ]
    );
}
