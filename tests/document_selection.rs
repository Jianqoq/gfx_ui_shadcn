use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps},
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        build::Widget,
        elements::{Rect, TextSelectionDocument},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    input::{Input, InputEvents, InputProps, InputState},
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
#[component(hierarchy:root {badge button link input})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    badge: Badge,
    #[child]
    button: Button,
    #[child]
    link: TextLink,
    #[child]
    input: Input,
}
fn setup(
    ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext,
) -> (Box<Scene>, Theme, TextSelectionDocument) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    ctx.default_font = FONT_FAMILY;
    let theme = Theme::default();
    theme.motion.set(MotionPolicy::Instant);
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .width(px(400.))
        .height(px(180.))
        .flex_direction(flex_column());
    scene
        .badge
        .configure(
            &theme,
            BadgeProps {
                label: "Verified",
                ..Default::default()
            },
        )
        .unwrap();
    scene
        .button
        .configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Run",
                ..Default::default()
            },
            ButtonEvents::default(),
        )
        .unwrap();
    scene
        .link
        .configure(
            ctx,
            &theme,
            None,
            TextLinkProps {
                label: "Docs",
                href: Some("#docs"),
                ..Default::default()
            },
            TextLinkEvents::new(|_, _| Ok(())),
        )
        .unwrap();
    scene
        .input
        .configure(
            ctx,
            &theme,
            &InputState::new("Private editor"),
            InputProps {
                accessible_name: "Editor",
                ..Default::default()
            },
            InputEvents::default(),
        )
        .unwrap();
    let document = TextSelectionDocument::new(ctx, scene.root.as_ref()).unwrap();
    settled_semantic_snapshot(scene.as_mut(), ctx, (400., 180.)).unwrap();
    (scene, theme, document)
}
#[test]
fn actual_components_share_prepared_document_ranges_without_joining_the_editor() {
    with_build_context(|ctx| {
        let (scene, _, document) = setup(ctx);
        let group = document.selection();
        for label in [&scene.badge.label, &scene.button.label, &scene.link.label] {
            assert!(group.contains_member(label.id()));
        }
        group.select_all().unwrap();
        assert_eq!(
            group.selected_text().as_deref(),
            Some("Verified\nRun\nDocs")
        );
        assert!(group.commands().copy.is_enabled());
        assert!(group.commands().select_all.is_enabled());
    });
}
#[test]
fn input_placeholder_is_pseudo_content_and_never_joins_a_document_range() {
    with_build_context(|ctx| {
        let (mut scene, theme, document) = setup(ctx);
        scene
            .input
            .configure(
                ctx,
                &theme,
                &InputState::new(""),
                InputProps {
                    accessible_name: "Editor",
                    placeholder: "Private placeholder",
                },
                InputEvents::default(),
            )
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (400., 180.)).unwrap();
        document.selection().select_all().unwrap();
        assert_eq!(
            document.selection().selected_text().as_deref(),
            Some("Verified\nRun\nDocs"),
            "A native input's placeholder must not become a separate document text node"
        );
    });
}

#[test]
fn decorative_button_paint_does_not_replace_text_as_the_pointer_target() {
    with_build_context(|ctx| {
        let (mut scene, _, _document) = setup(ctx);
        scene.button.label.automation_id("button-text");
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 180.)).unwrap();
        let bounds = snapshot
            .unique_node_by_automation_id("button-text")
            .unwrap()
            .bounds;
        let mut hit = gfx_ui_shadcn::gfx_ui::hit_test::result::BoxHitTestResult::new();
        scene
            .hit_test(&mut hit, bounds.center().unwrap(), None)
            .unwrap();
        assert_eq!(
            hit.entries().first().map(|entry| entry.target),
            Some(scene.button.label.id()),
            "A paint-only focus layer intercepted the native text hit"
        );
    });
}

#[test]
fn rejected_link_reconfiguration_preserves_the_existing_document_text_and_destination() {
    with_build_context(|ctx| {
        let (mut scene, theme, document) = setup(ctx);
        let group = document.selection();
        group.select_all().unwrap();
        let before = group.range();
        assert!(
            scene
                .link
                .configure(
                    ctx,
                    &theme,
                    None,
                    TextLinkProps {
                        label: "Rejected",
                        href: None,
                        ..Default::default()
                    },
                    TextLinkEvents::new(|_, _| Ok(()))
                )
                .is_err()
        );
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 180.)).unwrap();
        assert_eq!(group.range(), before);
        assert_eq!(
            group.selected_text().as_deref(),
            Some("Verified\nRun\nDocs")
        );
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|n| n.url.as_deref() == Some("#docs"))
        );
    });
}
