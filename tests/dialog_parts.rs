use gfx_ui_shadcn::{
    button::ButtonEvents,
    dialog::*,
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {footer})]
struct FooterHost {
    #[child]
    root: Rect,
    #[child]
    footer: DialogFooter,
}

#[test]
fn footer_matches_source_negative_margins_and_style_chrome_without_replacing_parts() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut host = FooterHost::build(ctx).unwrap();
        host.root
            .width(px(384.0))
            .pad(px(16.0))
            .flex_direction(flex_column());
        host.footer
            .configure(
                ctx,
                &theme,
                DialogFooterProps {
                    show_close_button: true,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let id = host.footer.id();
        let button = host.footer.close.id();
        for (style, width, height) in [
            (Style::Nova, 384.0, 65.0),
            (Style::Vega, 352.0, 36.0),
            (Style::Nova, 384.0, 65.0),
        ] {
            theme.style.set(style);
            let snapshot = semantic_snapshot(&mut *host, ctx, (384.0, 300.0)).unwrap();
            let b = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Button)
                .unwrap();
            assert_eq!(b.name.as_deref(), Some("Close"));
            let size = host.footer.root.get_size();
            assert_eq!(size, (width, height));
            assert_eq!(host.footer.id(), id);
            assert_eq!(host.footer.close.id(), button);
        }
    });
}

#[test]
fn title_and_description_keep_source_line_boxes_through_theme_changes() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut title = DialogTitle::build(ctx).unwrap();
        let mut description = DialogDescription::build(ctx).unwrap();
        title.configure(&theme, "Edit profile");
        description.configure(&theme, "Description");
        let id = title.id();
        for (style, line_height) in [
            (Style::Nova, 16.0),
            (Style::Vega, 14.0),
            (Style::Nova, 16.0),
        ] {
            theme.style.set(style);
            for mode in [Mode::Light, Mode::Dark] {
                theme.set_mode(mode);
                let snapshot = semantic_snapshot(&mut *title, ctx, (600.0, 100.0)).unwrap();
                assert_eq!(snapshot.nodes[0].role, SemanticRole::Heading);
                assert_eq!(snapshot.nodes[0].heading_level, Some(2));
                assert_eq!(snapshot.nodes[0].name.as_deref(), Some("Edit profile"));
                semantic_snapshot(&mut *description, ctx, (600.0, 100.0)).unwrap();
                assert_eq!(title.root.get_size().1, line_height);
                assert_eq!(description.root.get_size().1, 20.0);
                assert_eq!(title.id(), id);
            }
        }
    });
}

#[test]
fn overlay_uses_native_gaussian_backdrop_and_is_not_an_accessible_control() {
    with_build_context(|ctx| {
        let mut overlay = DialogOverlay::build(ctx).unwrap();
        let opacity = gfx_ui_shadcn::gfx_ui::var::StateCell::new(1.0);
        overlay.configure(ctx, &opacity).unwrap();
        assert_eq!(overlay.root.get_backdrop_blur(), Some(4.0));
        let snapshot = semantic_snapshot(&mut *overlay, ctx, (640.0, 480.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .all(|n| n.role != SemanticRole::Button)
        );
        opacity.set(0.0);
        semantic_snapshot(&mut *overlay, ctx, (640.0, 480.0)).unwrap();
        assert_eq!(overlay.root.get_backdrop_blur(), Some(4.0));
    });
}

#[test]
fn content_uses_the_window_breakpoint_and_keeps_default_close_and_stable_layout_during_fade() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let viewport = gfx_ui_shadcn::gfx_ui::var::StateCell::new((960.0, 720.0));
        let progress = gfx_ui_shadcn::gfx_ui::var::StateCell::new(1.0);
        let mut content: Box<DialogContent> = DialogContent::build(ctx).unwrap();
        content
            .configure(
                ctx,
                &theme,
                DialogContentProps {
                    viewport: Some(&viewport),
                    progress: Some(&progress),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let id = content.popup_id();
        for (style, window, width) in [
            (Style::Nova, 960.0, 384.0),
            (Style::Nova, 480.0, 448.0),
            (Style::Vega, 960.0, 448.0),
            (Style::Vega, 480.0, 448.0),
        ] {
            theme.style.set(style);
            viewport.set((window, 720.0));
            let snapshot = semantic_snapshot(&mut *content, ctx, (window, 720.0)).unwrap();
            let popup = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Dialog);
            assert!(
                popup.is_some(),
                "nodes={:?}; sizes={:?}/{:?}/{:?}",
                snapshot.nodes,
                content.root.root.get_size(),
                content.root.surface.get_size(),
                content.root.content.popup.get_size()
            );
            let popup = popup.unwrap();
            assert_eq!(popup.bounds.width, width);
            assert_eq!(snapshot.nodes.iter().filter(|n|n.role==SemanticRole::Button&&n.name.as_deref()==Some("Close")).count(),1);
            let size = content.root.content.popup.get_size();
            for p in [0.0, 0.5, 1.0] {
                progress.set(p);
                semantic_snapshot(&mut *content, ctx, (window, 720.0)).unwrap();
                assert_eq!(content.root.content.popup.get_size(), size);
                assert_eq!(content.popup_id(), id);
            }
        }
    });
}

#[test]
fn replacing_a_content_viewport_retires_the_previous_source_and_removes_default_close() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let first = gfx_ui_shadcn::gfx_ui::var::StateCell::new((480.0, 720.0));
        let second = gfx_ui_shadcn::gfx_ui::var::StateCell::new((960.0, 720.0));
        let mut content: Box<DialogContent> = DialogContent::build(ctx).unwrap();
        for source in [&first, &second] {
            content
                .configure(
                    ctx,
                    &theme,
                    DialogContentProps {
                        viewport: Some(source),
                        show_close_button: false,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
        }
        first.set((300.0, 400.0));
        let snapshot = semantic_snapshot(&mut *content, ctx, (960.0, 720.0)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Dialog)
                .unwrap()
                .bounds
                .width,
            384.0
        );
        assert!(
            snapshot
                .nodes
                .iter()
                .all(|n| n.role != SemanticRole::Button)
        );
    });
}

#[test]
fn custom_radius_uses_the_pinned_globals_multiplier_for_popup_and_nova_footer() {
    use gfx_ui_shadcn::gfx_ui::devtools::DevtoolsStyleProperty as Property;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut content: Box<DialogContent> = DialogContent::build(ctx).unwrap();
        content
            .configure(
                ctx,
                &theme,
                DialogContentProps::default(),
                ButtonEvents::default(),
            )
            .unwrap();
        let mut footer: Box<DialogFooter> = DialogFooter::build(ctx).unwrap();
        footer
            .configure(
                ctx,
                &theme,
                DialogFooterProps::default(),
                ButtonEvents::default(),
            )
            .unwrap();
        assert!(
            include_str!("../upstream/reference-globals.css")
                .contains("--radius-xl: calc(var(--radius) * 1.4)")
        );
        for radius in [0.0, 2.0, 10.0, 20.0] {
            let mut tokens = theme.tokens.get_val();
            tokens.radius = radius;
            theme.tokens.set(tokens);
            assert_eq!(
                content
                    .root
                    .content
                    .popup
                    .devtools_style_snapshot()
                    .value(Property::RectRadiusTopLeft),
                Some(radius * 1.4)
            );
            assert_eq!(
                footer
                    .root
                    .devtools_style_snapshot()
                    .value(Property::RectRadiusBottomLeft),
                Some(radius * 1.4)
            );
        }
    });
}

#[test]
fn footer_justifies_at_the_end_only_at_the_official_sm_breakpoint() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let viewport = gfx_ui_shadcn::gfx_ui::var::StateCell::new(639.0);
        let mut host = FooterHost::build(ctx).unwrap();
        host.root
            .width(px(384.0))
            .pad(px(16.0))
            .flex_direction(flex_column());
        host.footer
            .configure(
                ctx,
                &theme,
                DialogFooterProps {
                    viewport_width: Some(&viewport),
                    show_close_button: true,
                },
                ButtonEvents::default(),
            )
            .unwrap();
        host.footer.root.height(px(200.0));
        assert!(include_str!("../upstream/base/dialog.tsx").contains("sm:justify-end"));
        for (width, expected_y) in [(639.0, 152.0), (640.0, 17.0), (480.0, 152.0)] {
            viewport.set(width);
            semantic_snapshot(&mut *host, ctx, (384.0, 400.0)).unwrap();
            let y = host.footer.close.get_base().get_global_pos().1
                - host.footer.root.get_base().get_global_pos().1;
            assert_eq!(y, expected_y);
        }
    });
}

#[test]
fn footer_content_presence_follows_a_committed_add_or_clear_in_the_same_layout_pass() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let viewport = gfx_ui_shadcn::gfx_ui::var::StateCell::new(480.0);
        let mut host = FooterHost::build(ctx).unwrap();
        host.root
            .width(px(384.0))
            .pad(px(16.0))
            .flex_direction(flex_column());
        host.footer
            .configure(
                ctx,
                &theme,
                DialogFooterProps {
                    viewport_width: Some(&viewport),
                    show_close_button: true,
                },
                ButtonEvents::default(),
            )
            .unwrap();
        host.footer.root.height(px(200.0));
        semantic_snapshot(&mut *host, ctx, (384.0, 400.0)).unwrap();
        host.footer
            .body
            .handle()
            .push_with::<Rect, _>(|row, _| {
                row.width(px(20.0)).height(px(20.0));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *host, ctx, (384.0, 400.0)).unwrap();
        let y = host.footer.close.get_base().get_global_pos().1
            - host.footer.root.get_base().get_global_pos().1;
        assert_eq!(y, 124.0);
        host.footer.body.handle().clear().unwrap();
        semantic_snapshot(&mut *host, ctx, (384.0, 400.0)).unwrap();
        let y = host.footer.close.get_base().get_global_pos().1
            - host.footer.root.get_base().get_global_pos().1;
        assert_eq!(y, 152.0);
    });
}

#[test]
fn unstyled_native_buttons_center_their_caption_like_the_source_button_default() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut button = DialogButton::build(ctx).unwrap();
        button
            .configure_action(
                ctx,
                &Theme::default(),
                DialogButtonProps {
                    label: "Cursor target",
                    ..Default::default()
                },
                DialogActionState {
                    disabled: &gfx_ui_shadcn::gfx_ui::var::StateCell::new(false),
                    expanded: None,
                    has_popup: false,
                },
                ButtonEvents::default(),
            )
            .unwrap();
        button
            .width(px(220.))
            .height(px(70.))
            .automation_id("button");
        button.label.automation_id("caption");
        let snapshot = semantic_snapshot(button.as_mut(), ctx, (220., 70.)).unwrap();
        let outer = snapshot
            .unique_node_by_automation_id("button")
            .unwrap()
            .bounds;
        let caption = snapshot
            .unique_node_by_automation_id("caption")
            .unwrap()
            .bounds;
        assert!(
            (caption.x + caption.width / 2. - outer.x - outer.width / 2.).abs() < 0.001,
            "the native default button left-aligned its caption inside an authored width"
        );
        assert!((caption.y + caption.height / 2. - outer.y - outer.height / 2.).abs() < 0.001);
        button.justify_content(justify_flex_start());
        let snapshot = semantic_snapshot(button.as_mut(), ctx, (220., 70.)).unwrap();
        let caption = snapshot
            .unique_node_by_automation_id("caption")
            .unwrap()
            .bounds;
        assert_eq!(
            caption.x, outer.x,
            "authored alignment must override the button default"
        );
    });
}
