//! A native password keeps successful form data separate from its visual/accessibility value.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts;
use gfx_ui_shadcn::{
    form::{FieldProps, Form},
    gfx_ui::{
        build::Widget,
        elements::Rect,
        macros::component,
        semantics::{AutomationValue, SemanticRole},
        testing::semantic_snapshot,
    },
    input::{Input, InputEvents, InputProps, InputState},
    theme::Theme,
};
#[component(hierarchy:root {form {input}})]
struct Case {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    input: Input,
}
#[test]
fn password_masks_automation_but_submits_the_real_value_and_retains_identity() {
    with_fonts(|ctx| {
        let mut case = Case::build(ctx).unwrap();
        let state = InputState::password("A😀B");
        case.input
            .configure(
                ctx,
                &Theme::default(),
                &state,
                InputProps {
                    accessible_name: "Password",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        let owner = case.form.context();
        owner
            .bind(
                ctx,
                case.input.as_ref(),
                FieldProps {
                    name: Some("credential"),
                },
            )
            .unwrap();
        let mut original = None;
        for hidden in [true, false, true] {
            state.obscured.set(hidden);
            let snapshot = semantic_snapshot(case.as_mut(), ctx, (600., 240.)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::TextField)
                .unwrap();
            assert_eq!(node.protected, Some(hidden));
            if hidden {
                assert!(!snapshot.nodes.iter().any(|node| matches!(&node.value,Some(AutomationValue::Text(value)) if value.contains("A😀B"))), "the component subtree must not expose the raw password");
            }
            assert_eq!(
                node.value,
                Some(AutomationValue::Text(
                    if hidden { "••••" } else { "A😀B" }.into()
                ))
            );
            assert_eq!(node.name.as_deref(), Some("Password"));
            assert!(node.value_settable);
            if let Some(id) = original {
                assert_eq!(node.id, id);
            }
            original = Some(node.id);
            assert_eq!(
                owner.data(ctx).unwrap().entries,
                [("credential".into(), "A😀B".into())]
            );
            assert_eq!(case.input.root.text.get_buffer().lines[0].text(), "A😀B");
        }
        state.disabled.set(true);
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        state.disabled.set(false);
        state.value.set(String::new());
        let snapshot = semantic_snapshot(case.as_mut(), ctx, (600., 240.)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::TextField)
            .unwrap();
        assert_eq!(node.value, Some(AutomationValue::Text(String::new())));
        assert!(state.obscured.get_val());
    });
}
