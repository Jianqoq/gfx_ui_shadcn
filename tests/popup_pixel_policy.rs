//! Animation progress cannot replace the caller's stable presentation policy.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button::ButtonEvents,
    dialog::{DialogContent, DialogContentProps},
    gfx_ui::{build::Widget, elements::Text, testing::with_build_context, var::StateCell},
    hover_card::{HoverCardContent, HoverCardContentProps},
    navigation_menu::{
        NavigationMenu, NavigationMenuEvents, NavigationMenuProps, NavigationMenuState,
    },
    popover::{PopoverContent, PopoverContentProps},
    select::{Select, SelectContent, SelectContentProps, SelectEvents, SelectState},
    theme::{FONT_INTER, Theme},
    tooltip::{AnchorRect, TooltipContent, TooltipContentProps},
};

macro_rules! policy_case {
    ($name:ident, $content:ty, $props:ident) => {
        #[test]
        fn $name() {
            with_build_context(|ctx| {
                ctx.set_pixel_align(true);
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let theme = Theme::default();
                theme.provide_window_text_style(ctx).unwrap();
                let anchor = StateCell::new(Some(AnchorRect {
                    x: 123.25,
                    y: 87.75,
                    width: 100.5,
                    height: 32.25,
                }));
                let progress = StateCell::new(1.0);
                let mut content = <$content>::build(ctx).unwrap();
                let props = || $props {
                    progress: Some(&progress),
                    ..$props::new(&anchor)
                };
                content.configure(ctx, &theme, props()).unwrap();
                content.body_mut().text("Stable glyph layout".to_owned());
                frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
                let owner = content.body_mut().id();
                let glyphs: Vec<_> = content
                    .body_mut()
                    .get_buffer()
                    .layout_runs()
                    .map(|run| run.glyphs.as_ptr())
                    .collect();
                assert!(!glyphs.is_empty());

                for value in [0.0, 0.5, 0.999_99, 1.0, 0.75, 1.000_1, -0.000_1, 1.0] {
                    progress.set(value);
                    frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
                    assert!(
                        content.inner.popup.get_base().pixel_snap_scope_enabled(),
                        "animation progress {value} disabled descendant fitting"
                    );
                    assert!(content.body_mut().get_base().pixel_snap_enabled());
                    assert_eq!(content.body_mut().id(), owner);
                    assert_eq!(
                        content
                            .body_mut()
                            .get_buffer()
                            .layout_runs()
                            .map(|run| run.glyphs.as_ptr())
                            .collect::<Vec<_>>(),
                        glyphs,
                        "paint-only progress reshaped unchanged text"
                    );
                }

                let policy = StateCell::new(false);
                content.inner.popup.pixel_snap_scope(&policy);
                content.configure(ctx, &theme, props()).unwrap();
                frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
                assert!(
                    !content.inner.popup.get_base().pixel_snap_scope_enabled(),
                    "reconfiguration replaced the caller's explicit opt-out"
                );
                policy.set(true);
                frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
                assert!(
                    content.inner.popup.get_base().pixel_snap_scope_enabled(),
                    "the caller's live policy was detached"
                );
                progress.set(0.3);
                frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
                assert!(content.inner.popup.get_base().pixel_snap_scope_enabled());
            });
        }
    };
}

policy_case!(
    popover_keeps_its_presentation_policy_during_animation,
    PopoverContent<Text>,
    PopoverContentProps
);
policy_case!(
    hover_card_keeps_its_presentation_policy_during_animation,
    HoverCardContent<Text>,
    HoverCardContentProps
);
policy_case!(
    tooltip_keeps_its_presentation_policy_during_animation,
    TooltipContent<Text>,
    TooltipContentProps
);

#[test]
fn dialog_keeps_fitting_and_the_callers_live_policy_across_progress_and_reconfiguration() {
    with_build_context(|ctx| {
        ctx.set_pixel_align(true);
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.provide_window_text_style(ctx).unwrap();
        let viewport = StateCell::new((640., 480.));
        let progress = StateCell::new(1.);
        let props = || DialogContentProps {
            viewport: Some(&viewport),
            progress: Some(&progress),
            ..Default::default()
        };
        let mut content = DialogContent::<Text>::build(ctx).unwrap();
        content
            .configure(ctx, &theme, props(), ButtonEvents::default())
            .unwrap();
        content
            .root
            .content
            .body
            .text("Retained dialog text".to_owned());
        frames::idle(content.as_mut(), ctx, viewport.get_val()).unwrap();
        let body = content.root.content.body.id();
        let glyphs: Vec<_> = content
            .root
            .content
            .body
            .get_buffer()
            .layout_runs()
            .map(|run| run.glyphs.as_ptr())
            .collect();
        assert!(!glyphs.is_empty());
        for value in [0., 0.5, 0.999_99, 1., 0.75, 1.000_1, -0.000_1, 1.] {
            progress.set(value);
            frames::idle(content.as_mut(), ctx, viewport.get_val()).unwrap();
            assert!(
                content
                    .root
                    .content
                    .popup
                    .get_base()
                    .pixel_snap_scope_enabled(),
                "dialog progress {value} disabled descendant fitting"
            );
            assert!(content.root.content.body.get_base().pixel_snap_enabled());
            assert_eq!(content.root.content.body.id(), body);
            assert_eq!(
                content
                    .root
                    .content
                    .body
                    .get_buffer()
                    .layout_runs()
                    .map(|run| run.glyphs.as_ptr())
                    .collect::<Vec<_>>(),
                glyphs,
                "paint-only dialog progress reshaped unchanged text"
            );
        }
        let policy = StateCell::new(false);
        content.root.content.popup.pixel_snap_scope(&policy);
        content
            .configure(ctx, &theme, props(), ButtonEvents::default())
            .unwrap();
        frames::idle(content.as_mut(), ctx, viewport.get_val()).unwrap();
        assert!(
            !content
                .root
                .content
                .popup
                .get_base()
                .pixel_snap_scope_enabled(),
            "dialog reconfiguration replaced caller opt-out"
        );
        policy.set(true);
        progress.set(0.3);
        frames::idle(content.as_mut(), ctx, viewport.get_val()).unwrap();
        assert!(
            content
                .root
                .content
                .popup
                .get_base()
                .pixel_snap_scope_enabled(),
            "dialog detached the caller's policy binding"
        );
    });
}

#[test]
fn closed_select_preserves_fitting_permission_and_live_caller_policy_when_reconfigured() {
    with_build_context(|ctx| {
        ctx.set_pixel_align(true);
        let theme = Theme::default();
        let select = Select::<String>::build(ctx).unwrap();
        select
            .configure(ctx, &SelectState::default(), SelectEvents::default())
            .unwrap();
        let context = select.context();
        let mut content = SelectContent::<String>::build(ctx).unwrap();
        content
            .configure(ctx, &theme, &context, SelectContentProps::default())
            .unwrap();
        frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(
            content.popup_mut().get_base().pixel_snap_scope_enabled(),
            "select's closed progress must not disable fitting permission"
        );
        let policy = StateCell::new(false);
        content.popup_mut().pixel_snap_scope(&policy);
        content
            .configure(ctx, &theme, &context, SelectContentProps::default())
            .unwrap();
        frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(
            !content.popup_mut().get_base().pixel_snap_scope_enabled(),
            "select reconfiguration replaced caller opt-out"
        );
        for allowed in [true, false, true] {
            policy.set(allowed);
            frames::idle(content.as_mut(), ctx, (640., 480.)).unwrap();
            assert_eq!(
                content.popup_mut().get_base().pixel_snap_scope_enabled(),
                allowed,
                "select detached the caller's policy binding"
            );
        }
    });
}

#[test]
fn navigation_menu_preserves_fitting_permission_and_live_caller_policy_when_reconfigured() {
    with_build_context(|ctx| {
        ctx.set_pixel_align(true);
        let theme = Theme::default();
        let state = NavigationMenuState::<usize>::default();
        let mut menu = NavigationMenu::<usize>::build(ctx).unwrap();
        menu.configure(
            ctx,
            &theme,
            &state,
            NavigationMenuProps::default(),
            NavigationMenuEvents::default(),
        )
        .unwrap();
        frames::idle(menu.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(
            menu.positioner_mut()
                .surface_mut()
                .get_base()
                .pixel_snap_scope_enabled(),
            "navigation fade must not disable fitting permission"
        );
        let policy = StateCell::new(false);
        menu.positioner_mut()
            .surface_mut()
            .pixel_snap_scope(&policy);
        menu.configure(
            ctx,
            &theme,
            &state,
            NavigationMenuProps::default(),
            NavigationMenuEvents::default(),
        )
        .unwrap();
        frames::idle(menu.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(
            !menu
                .positioner_mut()
                .surface_mut()
                .get_base()
                .pixel_snap_scope_enabled(),
            "navigation reconfiguration replaced caller opt-out"
        );
        for allowed in [true, false, true] {
            policy.set(allowed);
            frames::idle(menu.as_mut(), ctx, (640., 480.)).unwrap();
            assert_eq!(
                menu.positioner_mut()
                    .surface_mut()
                    .get_base()
                    .pixel_snap_scope_enabled(),
                allowed,
                "navigation detached the caller's policy binding"
            );
        }
    });
}
