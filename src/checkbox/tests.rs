use super::*;
use crate::{
    data::{Reading, SourceElement},
    form::{ButtonType, Form},
    theme::Theme,
};
use gfx_ui::{
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::rc::Rc;

#[test]
fn authored_checkbox_keeps_its_identity_and_retires_old_selection_attributes() {
    with_build_context(|ctx| {
        let mut checkbox = CheckboxRender::<DynChildren>::build(ctx).unwrap();
        let root = checkbox.root.id();
        let current = CheckableState::new(true);
        let retired = CheckableState::default();
        let mixed = StateCell::new(true);
        let authored = State::new(
            Attributes::default()
                .with("slot", "authored")
                .without("indeterminate"),
        );
        let theme = Theme::default();
        let data = Reading::new(ctx, Rc::downgrade(&checkbox.get_base().get_redraw_signal()));
        checkbox
            .configure_render(
                ctx,
                &theme,
                &retired,
                Default::default(),
                Default::default(),
            )
            .unwrap();
        checkbox
            .configure_render(
                ctx,
                &theme,
                &current,
                CheckboxRenderProps {
                    checkbox: CheckboxProps {
                        accessible_name: "Author",
                        indeterminate: Some(&mixed),
                        ..Default::default()
                    },
                    native_button: true,
                    attributes: Some(&authored),
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        checkbox.automation_id("checkbox");
        let snapshot = settled_semantic_snapshot(checkbox.as_mut(), ctx, (64.0, 64.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("checkbox").unwrap();
        assert_eq!(checkbox.id(), root);
        assert_eq!(node.name.as_deref(), Some("Author"));
        assert_eq!(node.role, SemanticRole::Checkbox);
        assert_eq!(node.indeterminate, Some(true));
        assert!(data.element(ctx, root) == Some(SourceElement::Button));
        assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("authored"));
        assert!(!data.contains(ctx, root, "checked"));
        assert!(!data.contains(ctx, root, "unchecked"));
        assert!(!data.contains(ctx, root, "indeterminate"));
        authored.set(Attributes::default());
        assert!(data.contains(ctx, root, "indeterminate"));
        mixed.set(false);
        assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("checkbox"));
        assert!(data.contains(ctx, root, "checked"));
        assert!(!data.contains(ctx, root, "indeterminate"));
        retired.disabled.set(true);
        assert!(!data.contains(ctx, root, "disabled"));
        current.checked.set(false);
        assert!(data.contains(ctx, root, "unchecked"));
    });
}

#[test]
fn rejected_cross_window_default_preserves_the_authored_link_and_checkedness() {
    with_build_context(|ctx| {
        let mut checkbox = CheckboxRender::<DynChildren>::build(ctx).unwrap();
        let theme = Theme::default();
        let link = CheckboxRenderLink::new("#initial", |_, _| Ok(()));
        checkbox
            .configure_render(
                ctx,
                &theme,
                &CheckableState::new(true),
                CheckboxRenderProps {
                    link: Some(&link),
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        checkbox.automation_id("checkbox");

        with_build_context(|foreign| {
            let form = Form::build(foreign).unwrap().context();
            assert!(
                checkbox
                    .configure_render(
                        ctx,
                        &theme,
                        &CheckableState::default(),
                        CheckboxRenderProps {
                            native_button: true,
                            form: ButtonFormProps {
                                button_type: ButtonType::Submit,
                                owner: Some(&form),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        Default::default(),
                    )
                    .is_err()
            );
        });
        let snapshot = settled_semantic_snapshot(checkbox.as_mut(), ctx, (64.0, 64.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("checkbox").unwrap();
        assert_eq!(node.url.as_deref(), Some("#initial"));
        assert_eq!(node.checked, Some(true));
    });
}
