//! Author-owned children survive accepted and rejected ButtonContent reconfiguration.
#[path = "support/context.rs"]
mod context;

use gfx_ui_shadcn::{
    button::{ButtonContent, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, Text},
        motion::MotionPolicy,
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
