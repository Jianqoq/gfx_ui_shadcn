//! Author-owned children survive accepted and rejected ButtonContent reconfiguration.
#[path = "support/context.rs"]
mod context;

use gfx_ui_shadcn::{
    button::{
        ButtonContent, ButtonEvents, ButtonLinkProps, ButtonProps, ButtonSize, ButtonVariant,
    },
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, Text},
        motion::MotionPolicy,
        semantics::SemanticRole,
        testing::settled_semantic_snapshot,
    },
    theme::Theme,
};

#[test]
fn authored_button_keeps_child_identity_and_previous_configuration_on_rejection() {
    context::with_fonts(|ctx| {
        let mut button = ButtonContent::<DynChildren>::build(ctx).unwrap();
        button.automation_id("button");
        button
            .content
            .handle()
            .push_with::<Text, _>(|child, _| {
                child
                    .text("New message".to_owned())
                    .automation_id("authored-label");
                Ok(())
            })
            .unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    accessible_name: Some("Original"),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let initial = settled_semantic_snapshot(button.as_mut(), ctx, (230., 80.)).unwrap();
        let root = initial.unique_node_by_automation_id("button").unwrap();
        let label = initial
            .unique_node_by_automation_id("authored-label")
            .unwrap();
        let id = button.id();
        let height = ctx.tree.size(id).unwrap().1;

        assert!(
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        accessible_name: Some("Rejected"),
                        leading_icon: Some("<svg/>"),
                        size: ButtonSize::Lg,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .is_err()
        );
        let rejected = settled_semantic_snapshot(button.as_mut(), ctx, (230., 80.)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().1, height);
        assert_eq!(
            rejected
                .unique_node_by_automation_id("button")
                .unwrap()
                .name
                .as_deref(),
            Some("Original")
        );
        assert_eq!(
            rejected
                .unique_node_by_automation_id("authored-label")
                .unwrap()
                .id,
            label.id
        );

        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    accessible_name: Some("Retained"),
                    size: ButtonSize::Lg,
                    variant: ButtonVariant::Ghost,
                    native_button: false,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let next = settled_semantic_snapshot(button.as_mut(), ctx, (230., 80.)).unwrap();
        let next_root = next.unique_node_by_automation_id("button").unwrap();
        let next_label = next.unique_node_by_automation_id("authored-label").unwrap();
        assert_eq!(next_root.id, root.id);
        assert_eq!(next_root.name.as_deref(), Some("Retained"));
        assert_eq!(next_label.id, label.id);
        assert_eq!(next_label.parent, Some(root.id));
        assert!(ctx.tree.size(id).unwrap().1 > height);
    });
}

#[test]
fn styled_link_reconfigures_in_place_and_clears_the_destination_when_it_becomes_a_button() {
    context::with_fonts(|ctx| {
        let mut action = ButtonContent::<DynChildren>::build(ctx).unwrap();
        action.automation_id("action");
        action
            .content
            .handle()
            .push_with::<Text, _>(|label, _| {
                label.text("Details".to_owned()).automation_id("label");
                Ok(())
            })
            .unwrap();
        let theme = Theme::default();
        let first = ButtonLinkProps {
            label: "Details",
            href: "",
            variant: ButtonVariant::Outline,
            ..Default::default()
        };
        action
            .configure_link(ctx, &theme, first, |_, _| Ok(()))
            .unwrap();
        let original = settled_semantic_snapshot(action.as_mut(), ctx, (230., 80.)).unwrap();
        let root = original.unique_node_by_automation_id("action").unwrap();
        let child = original.unique_node_by_automation_id("label").unwrap();
        assert_eq!(root.role, SemanticRole::Link);
        assert_eq!(root.url.as_deref(), Some(""));
        assert!(root.focusable && root.invokable);

        let next = ButtonLinkProps {
            href: "#more",
            accessible_name: Some("More details"),
            ..first
        };
        assert!(
            action
                .configure_link(
                    ctx,
                    &theme,
                    ButtonLinkProps {
                        label: "",
                        accessible_name: None,
                        ..next
                    },
                    |_, _| Ok(()),
                )
                .is_err()
        );
        let rejected = settled_semantic_snapshot(action.as_mut(), ctx, (230., 80.)).unwrap();
        assert_eq!(
            rejected.unique_node_by_automation_id("action").unwrap(),
            root
        );

        action
            .configure_link(ctx, &theme, next, |_, _| Ok(()))
            .unwrap();
        let updated = settled_semantic_snapshot(action.as_mut(), ctx, (230., 80.)).unwrap();
        let link = updated.unique_node_by_automation_id("action").unwrap();
        assert_eq!(link.id, root.id);
        assert_eq!(link.url.as_deref(), Some("#more"));
        assert_eq!(link.name.as_deref(), Some("More details"));
        assert_eq!(
            updated.unique_node_by_automation_id("label").unwrap().id,
            child.id
        );

        action
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Details",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let updated = settled_semantic_snapshot(action.as_mut(), ctx, (230., 80.)).unwrap();
        let button = updated.unique_node_by_automation_id("action").unwrap();
        assert_eq!(button.id, root.id);
        assert_eq!(button.role, SemanticRole::Button);
        assert_eq!(button.url, None);
    });
}
