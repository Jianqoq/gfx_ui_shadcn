use super::*;
#[test]
fn wrapped_label_decoration_does_not_occlude_its_native_control() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut label = FieldLabel::build(ctx).unwrap();
        label
            .configure(
                ctx,
                &Theme::default(),
                &FieldContext::default(),
                FieldLabelProps {
                    accessible_name: Some("Wrapped"),
                    placement: LabelPlacement::WrappedField,
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        label.width(px(160.0)).height(px(60.0));
        let target = StateCell::new(None);
        let output = target.clone();
        label
            .content
            .handle()
            .push_with::<Rect, _>(move |control, ctx| {
                control
                    .width(px(16.0))
                    .height(px(16.0))
                    .automation_id("nested-control");
                control.on_activated(ctx, |_| Ok(()));
                output.set(Some(control.id()));
                Ok(())
            })
            .unwrap();
        let snapshot =
            gfx_ui::testing::semantic_snapshot(label.as_mut(), ctx, (160.0, 60.0)).unwrap();
        let id = target.get_val().unwrap();
        let node = snapshot
            .unique_node_by_automation_id("nested-control")
            .unwrap();
        let mut hit = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(
            Widget::hit_test(
                label.as_ref(),
                &mut hit,
                (node.bounds.x + 8.0, node.bounds.y + 8.0),
                None
            )
            .unwrap()
        );
        assert!(
            hit.entries().iter().any(|entry| entry.target == id),
            "label decoration intercepted the control hit path"
        );
    });
}
#[test]
fn reconfiguring_a_wrapped_label_preserves_custom_control_handlers() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut label = FieldLabel::build(ctx).unwrap();
        let theme = Theme::default();
        let field = FieldContext::default();
        let props = FieldLabelProps {
            accessible_name: Some("Wrapped"),
            placement: LabelPlacement::WrappedField,
            has_custom_content: true,
            ..Default::default()
        };
        label.configure(ctx, &theme, &field, props).unwrap();
        let target = StateCell::new(None);
        let output = target.clone();
        label
            .content
            .handle()
            .push_with::<Rect, _>(move |control, ctx| {
                control
                    .width(px(16.0))
                    .height(px(16.0))
                    .automation_id("retained-control");
                control.on_activated(ctx, |_| Ok(()));
                control.on_hovered(ctx, |_| Ok(()));
                output.set(Some(control.id()));
                Ok(())
            })
            .unwrap();
        let initial =
            gfx_ui::testing::semantic_snapshot(label.as_mut(), ctx, (160.0, 60.0)).unwrap();
        assert!(
            initial
                .unique_node_by_automation_id("retained-control")
                .unwrap()
                .invokable
        );
        let target = target.get_val().unwrap();
        assert_eq!(
            gfx_ui::testing::pointer_handler_counts(ctx, target).hovered,
            1
        );
        label.configure(ctx, &theme, &field, props).unwrap();
        let updated =
            gfx_ui::testing::semantic_snapshot(label.as_mut(), ctx, (160.0, 60.0)).unwrap();
        let retained = updated
            .unique_node_by_automation_id("retained-control")
            .unwrap();
        assert!(retained.invokable);
        assert_eq!(
            gfx_ui::testing::pointer_handler_counts(ctx, target).hovered,
            1,
            "parent label reconfiguration retired a caller-owned control"
        );
    });
}

#[test]
fn field_label_replaces_empty_slots_with_real_children_when_reconfigured() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut label = FieldLabel::build(ctx).unwrap();
        let theme = Theme::default();
        let field = FieldContext::default();
        let ids = [label.text.id(), label.content.id()];
        for (text, has_custom_content, expected) in [
            ("", true, [Display::None, Display::Flex]),
            ("Notifications", false, [Display::Flex, Display::None]),
            ("", true, [Display::None, Display::Flex]),
        ] {
            label
                .configure(
                    ctx,
                    &theme,
                    &field,
                    FieldLabelProps {
                        text,
                        has_custom_content,
                        placement: LabelPlacement::WrappedField,
                        ..Default::default()
                    },
                )
                .unwrap();
            gfx_ui::testing::settled_semantic_snapshot(label.as_mut(), ctx, (160., 60.)).unwrap();
            assert_eq!(
                ids.map(|id| ctx.tree.node(id).unwrap().style().display),
                expected
            );
        }
    });
}

#[test]
fn switching_base_field_label_modes_keeps_the_same_accessible_reference() {
    use crate::{
        checkable::CheckableState,
        checkbox::Checkbox,
        field::{FieldLabelMode, FieldRoot},
    };
    use gfx_ui::{
        interaction::FocusPolicy,
        testing::{settled_semantic_snapshot, with_build_context},
    };

    #[component(hierarchy: field { label checkbox })]
    struct Scene {
        #[child]
        field: FieldRoot,
        #[child]
        label: FieldLabel,
        #[child]
        checkbox: Checkbox,
    }

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let field = FieldContext::default();
        scene
            .checkbox
            .configure(
                ctx,
                &theme,
                &CheckableState::default(),
                Default::default(),
                Default::default(),
            )
            .unwrap();
        scene.checkbox.automation_id("checkbox");
        scene.label.automation_id("label");
        let props = FieldLabelProps {
            text: "Subscription",
            ..Default::default()
        };
        let mut label_identity = None;
        for (mode, role) in [
            (FieldLabelMode::FocusOnly, SemanticRole::Generic),
            (FieldLabelMode::Native, SemanticRole::Label),
            (FieldLabelMode::FocusOnly, SemanticRole::Generic),
        ] {
            scene
                .label
                .configure_base_with_mode(ctx, &theme, &field, props, mode)
                .unwrap();
            let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (200., 120.)).unwrap();
            let label = snapshot.unique_node_by_automation_id("label").unwrap();
            let control = snapshot.unique_node_by_automation_id("checkbox").unwrap();
            assert_eq!(label.role, role);
            assert_eq!(label.name.as_deref(), Some("Subscription"));
            assert_eq!(label.id, *label_identity.get_or_insert(label.id));
            assert_eq!(control.labelled_by, [label.id]);
            assert!(!label.focusable, "Label must not create a second Tab stop");
            assert_eq!(
                scene.label.interaction_handle().focus_policy(),
                match mode {
                    FieldLabelMode::Native => FocusPolicy::Default,
                    FieldLabelMode::FocusOnly => FocusPolicy::PreserveOnPointer,
                },
                "Replacing the host must retire its subtree pointer policy",
            );
        }
    });
}
