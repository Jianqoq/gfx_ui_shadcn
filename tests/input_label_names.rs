//! An omitted aria-label is legal: associated labels provide the native relationship.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::settled_semantic_snapshot,
    },
    input::{Input, InputEvents, InputProps},
    label::{Label, LabelProps},
    text_field::TextFieldState,
    textarea::{Textarea, TextareaEvents, TextareaProps},
    theme::Theme,
};
#[component(hierarchy:root {label input textarea})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    input: Input,
    #[child]
    textarea: Textarea,
}
fn setup(ctx: &mut BuildContext) -> Box<Scene> {
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .width(px(400.))
        .height(px(220.))
        .flex_direction(flex_column());
    scene.input.automation_id("input");
    scene.textarea.automation_id("textarea");
    scene.label.automation_id("label");
    scene
}
#[test]
fn bare_input_and_textarea_accept_default_props_without_fabricating_a_name() {
    with_build_context(|ctx| {
        let mut scene = setup(ctx);
        scene
            .input
            .configure(
                ctx,
                &Theme::default(),
                &TextFieldState::default(),
                InputProps::default(),
                InputEvents::default(),
            )
            .unwrap();
        scene
            .textarea
            .configure(
                ctx,
                &Theme::default(),
                &TextFieldState::default(),
                TextareaProps::default(),
                TextareaEvents::default(),
            )
            .unwrap();
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 220.)).unwrap();
        for name in ["input", "textarea"] {
            assert_eq!(
                snapshot.unique_node_by_automation_id(name).unwrap().name,
                None
            );
        }
    });
}
#[test]
fn an_input_can_use_an_associated_label_without_an_explicit_name() {
    with_build_context(|ctx| {
        let mut scene = setup(ctx);
        scene.textarea.visible(false);
        scene
            .input
            .configure(
                ctx,
                &Theme::default(),
                &TextFieldState::new("Alice"),
                InputProps::default(),
                InputEvents::default(),
            )
            .unwrap();
        scene
            .label
            .configure(
                ctx,
                &Theme::default(),
                LabelProps {
                    text: "Account name",
                    target: Some(scene.input.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .label
            .link()
            .connect_text_input(ctx, scene.input.as_mut())
            .unwrap();
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 220.)).unwrap();
        let field = snapshot.unique_node_by_automation_id("input").unwrap();
        assert_eq!(field.name, None);
        assert_eq!(
            field.labelled_by,
            [snapshot.unique_node_by_automation_id("label").unwrap().id]
        );
    });
}
#[test]
fn removing_an_authored_name_clears_stale_metadata_on_both_editor_types() {
    with_build_context(|ctx| {
        let mut scene = setup(ctx);
        for name in ["Explicit", "", " \t "] {
            scene
                .input
                .configure(
                    ctx,
                    &Theme::default(),
                    &TextFieldState::default(),
                    InputProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
                .unwrap();
            scene
                .textarea
                .configure(
                    ctx,
                    &Theme::default(),
                    &TextFieldState::default(),
                    TextareaProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    TextareaEvents::default(),
                )
                .unwrap();
            let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 220.)).unwrap();
            for control in ["input", "textarea"] {
                assert_eq!(
                    snapshot
                        .unique_node_by_automation_id(control)
                        .unwrap()
                        .name
                        .as_deref(),
                    if name.trim().is_empty() {
                        None
                    } else {
                        Some(name)
                    }
                );
            }
        }
    });
}
