#[path = "support/context.rs"]
mod font_context;

use gfx_ui_shadcn::{
    form::{FieldProps, Form},
    gfx_ui::{
        build::Widget,
        macros::component,
        semantics::{AutomationValue, SemanticRole},
        testing::semantic_snapshot,
    },
    input::{FileInput, FileInputProps, FileInputState},
    theme::Theme,
};
use std::path::PathBuf;

#[component(hierarchy:form {file})]
struct Scene {
    #[child]
    form: Form,
    #[child]
    file: FileInput,
}

#[test]
fn a_named_file_has_one_focus_owner_and_live_required_form_participation() {
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let state = FileInputState::default();
        state.required.set(true);
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .file
            .configure(
                ctx,
                &theme,
                &state,
                FileInputProps {
                    accessible_name: "Picture",
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        let form = scene.form.context();
        form.bind(
            ctx,
            scene.file.as_ref(),
            FieldProps {
                name: Some("picture"),
            },
        )
        .unwrap();
        assert_eq!(form.data(ctx).unwrap().get("picture"), Some(""));
        assert_eq!(
            form.field_values(ctx)
                .unwrap()
                .get::<Vec<PathBuf>>("picture"),
            Some(&Vec::new())
        );
        assert!(!form.check_validity(ctx).unwrap());
        let snapshot = semantic_snapshot(scene.as_mut(), ctx, (360.0, 140.0)).unwrap();
        let control = snapshot
            .nodes
            .iter()
            .find(|node| node.name.as_deref() == Some("Picture"))
            .unwrap();
        assert_eq!(control.role, SemanticRole::Button);
        assert_eq!(
            control.value,
            Some(AutomationValue::Text("No file chosen".into()))
        );
        assert!(control.focusable);
        assert!(!control.value_settable);

        state.disabled.set(true);
        assert!(form.check_validity(ctx).unwrap());
        assert_eq!(form.data(ctx).unwrap().get("picture"), None);
        assert!(
            form.field_values(ctx)
                .unwrap()
                .get::<Vec<PathBuf>>("picture")
                .is_none()
        );
        let snapshot = semantic_snapshot(scene.as_mut(), ctx, (360.0, 140.0)).unwrap();
        let control = snapshot
            .nodes
            .iter()
            .find(|node| node.name.as_deref() == Some("Picture"))
            .unwrap();
        assert!(control.disabled);
        assert!(!control.focusable);
    });
}
