use super::*;
use crate::dialog::{Dialog, DialogContext, DialogEvents, DialogProps, DialogState, Presentation};
use gfx_ui::{
    motion::MotionPolicy,
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};

#[test]
fn application_dialog_mounts_at_its_requested_width_with_full_bleed_body() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        for width in [440.0, 570.0] {
            let mut dialog: Box<Dialog> = Dialog::build(ctx).unwrap();
            let state = DialogState::new(true);
            dialog
                .configure_with_layout::<Rect, _>(
                    ctx,
                    &theme,
                    &state,
                    (
                        DialogProps {
                            show_close_button: false,
                            ..Default::default()
                        },
                        DialogLayout {
                            max_width: Some(width),
                            padding: Some(0.0),
                        },
                    ),
                    DialogEvents::default(),
                    |body, _, _| {
                        body.height(px(32.0))
                            .semantic_role(SemanticRole::Group)
                            .automation_id("application-chrome");
                        Ok(())
                    },
                )
                .unwrap();
            let viewport = (960.0, 720.0);
            settled_semantic_snapshot(dialog.as_mut(), ctx, viewport).unwrap();
            let scene = settled_semantic_snapshot(dialog.as_mut(), ctx, viewport).unwrap();
            let popup = scene
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Dialog)
                .unwrap();
            let body = scene
                .unique_node_by_automation_id("application-chrome")
                .unwrap();
            // Headless semantics include the entrance paint transform. Read the popup's
            // measured layout to verify the configured outer dimensions.
            let popup_id = dialog.context().popup_id().unwrap();
            assert_eq!(ctx.tree.size(popup_id).unwrap(), (width, 32.0));
            assert_eq!(popup.bounds, body.bounds);
        }
    });
}

#[test]
fn application_layout_overrides_do_not_change_command_popup_recipes() {
    use crate::{style::Style, theme::Mode};

    with_build_context(|ctx| {
        for (style, width) in [(Style::Nova, 384.0), (Style::Vega, 448.0)] {
            let theme = Theme::new(Mode::Light, style);
            let presentation = StateCell::new(Presentation::Dialog);
            let mut content: Box<DialogContent<Rect>> = DialogContent::build(ctx).unwrap();
            content
                .configure_presentation(
                    ctx,
                    &theme,
                    DialogContentProps {
                        show_close_button: false,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                    &presentation,
                    DialogLayout {
                        max_width: Some(570.0),
                        padding: Some(12.0),
                    },
                )
                .unwrap();
            content.root.content.body.height(px(32.0));
            let viewport = (960.0, 720.0);
            settled_semantic_snapshot(content.as_mut(), ctx, viewport).unwrap();
            assert_eq!(
                content.root.content.popup.get_base().world_bounds().width(),
                570.0
            );

            presentation.set(Presentation::Command);
            settled_semantic_snapshot(content.as_mut(), ctx, viewport).unwrap();
            let popup = content.root.content.popup.get_base().world_bounds();
            let body = content.root.content.body.get_base().world_bounds();
            assert_eq!(popup.width(), width);
            assert_eq!(popup.origin(), body.origin());
            assert_eq!(popup.width(), body.width());
            assert_eq!(popup.y0, 240.0);
        }
    });
}

#[test]
fn application_popup_keeps_gutters_and_clamps_padding_on_live_viewport_changes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let viewport = StateCell::new((960.0, 720.0));
        let mut content: Box<DialogContent<Rect>> = DialogContent::build(ctx).unwrap();
        content
            .configure_presentation(
                ctx,
                &theme,
                DialogContentProps {
                    show_close_button: false,
                    viewport: Some(&viewport),
                    ..Default::default()
                },
                ButtonEvents::default(),
                &StateCell::new(Presentation::Dialog),
                DialogLayout {
                    max_width: Some(570.0),
                    padding: Some(12.0),
                },
            )
            .unwrap();
        content.root.content.body.height(px(32.0));
        let popup_id = content.popup_id();
        for (window, width, horizontal_padding) in [
            (960.0, 570.0, 12.0),
            (460.0, 428.0, 12.0),
            (44.0, 12.0, 6.0),
            (20.0, 0.0, 0.0),
            (700.0, 570.0, 12.0),
        ] {
            let viewport_size = (window, 720.0);
            viewport.set(viewport_size);
            settled_semantic_snapshot(content.as_mut(), ctx, viewport_size).unwrap();
            let popup = content.root.content.popup.get_base().world_bounds();
            let body = content.root.content.body.get_base().world_bounds();
            assert_eq!(content.popup_id(), popup_id);
            assert_eq!(popup.width(), width);
            assert_eq!(popup.center().x, f64::from(window) * 0.5);
            assert_eq!(body.x0 - popup.x0, horizontal_padding);
            assert_eq!(popup.x1 - body.x1, horizontal_padding);
            assert_eq!(body.y0 - popup.y0, 12.0);
        }
    });
}

#[test]
fn invalid_application_layout_is_rejected_before_replacing_the_dialog_state() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut dialog: Box<Dialog> = Dialog::build(ctx).unwrap();
        let body = |_: &mut Box<Rect>, _: &mut BuildContext, _: &DialogContext| Ok(());
        let open = DialogState::new(true);
        dialog
            .configure(
                ctx,
                &theme,
                &open,
                DialogProps::default(),
                DialogEvents::default(),
                body,
            )
            .unwrap();
        let layouts = [
            (Some(f32::NAN), None),
            (Some(f32::INFINITY), None),
            (Some(-1.0), None),
            (Some(0.0), None),
            (None, Some(f32::NAN)),
            (None, Some(f32::INFINITY)),
            (None, Some(-1.0)),
        ];
        for (max_width, padding) in layouts {
            let result = dialog.configure_with_layout(
                ctx,
                &theme,
                &DialogState::new(false),
                (DialogProps::default(), DialogLayout { max_width, padding }),
                DialogEvents::default(),
                body,
            );
            assert!(result.is_err());
            assert!(dialog.context().is_open());
        }
    });
}

#[test]
fn movable_popup_paints_at_the_clamped_position_without_moving_the_centered_layout() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let viewport = StateCell::new((960.0, 720.0));
        let remembered = StateCell::new(Some((350.0, 250.0)));
        let mut content: Box<DialogContent<Rect>> = DialogContent::build(ctx).unwrap();
        let popup_id = content.popup_id();
        let movement = Movement::new(popup_id, remembered.clone());
        content
            .configure_placement(
                ctx,
                &theme,
                DialogContentProps {
                    show_close_button: false,
                    viewport: Some(&viewport),
                    ..Default::default()
                },
                ButtonEvents::default(),
                &StateCell::new(Presentation::Dialog),
                super::Placement {
                    layout: DialogLayout {
                        max_width: Some(440.0),
                        padding: Some(0.0),
                    },
                    movement: Some(&movement),
                    ..Default::default()
                },
            )
            .unwrap();
        content.root.content.body.height(px(360.0));
        for (viewport_size, (x, y)) in [
            ((960.0, 720.0), (350.0, 250.0)),
            ((520.0, 480.0), (80.0, 120.0)),
            ((520.0, 300.0), (80.0, 0.0)),
            ((960.0, 720.0), (350.0, 250.0)),
        ] {
            viewport.set(viewport_size);
            settled_semantic_snapshot(content.as_mut(), ctx, viewport_size).unwrap();
            // The renderer publishes this measurement from on_layout_update in a native window.
            content
                .popup_size
                .set_if_changed(ctx.tree.size(popup_id).unwrap());
            settled_semantic_snapshot(content.as_mut(), ctx, viewport_size).unwrap();
            let popup = content.root.content.popup.get_base().world_bounds();
            assert_eq!((popup.x0, popup.y0), (x, y));
            let position = ctx.tree.layout(popup_id).unwrap().location;
            assert_eq!(position.x, (viewport_size.0 - popup.width() as f32) * 0.5);
            assert_eq!(remembered.get_val(), Some((350.0, 250.0)));
        }
        remembered.set(None);
        settled_semantic_snapshot(content.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let popup = content.root.content.popup.get_base().world_bounds();
        assert_eq!((popup.x0, popup.y0), (260.0, 180.0));
    });
}
