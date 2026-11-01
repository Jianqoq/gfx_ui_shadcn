use gfx_ui_shadcn::{
    gfx_ui::{
        animation::VisualTransition,
        build::Widget,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
    toggle::{
        Toggle, ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState,
        ToggleVariant, ToggleVisualState, style,
    },
};
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 4h8a4 4 0 0 1 0 8H6m0 0h9a4 4 0 0 1 0 8H6V4"/></svg>"#;
#[test]
fn official_sizes_icons_and_outline_borders_determine_native_intrinsic_width() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let mut toggle = Toggle::build(ctx).unwrap();
        let state = ToggleState::default();
        for (style, size, height, width) in [
            (Style::Nova, ToggleSize::Sm, 28.0, 34.0),
            (Style::Nova, ToggleSize::Default, 32.0, 36.0),
            (Style::Nova, ToggleSize::Lg, 36.0, 36.0),
            (Style::Vega, ToggleSize::Sm, 32.0, 36.0),
            (Style::Vega, ToggleSize::Default, 36.0, 36.0),
            (Style::Vega, ToggleSize::Lg, 40.0, 40.0),
        ] {
            theme.style.set(style);
            toggle
                .configure(
                    ctx,
                    &theme,
                    &state,
                    ToggleProps {
                        icon: Some(ICON),
                        size,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
                .unwrap();
            semantic_snapshot(toggle.as_mut(), ctx, (300.0, 120.0)).unwrap();
            let b = toggle.get_base().world_bounds();
            assert_eq!((b.width(), b.height()), (width, height));
        }
        theme.style.set(Style::Nova);
        toggle
            .configure(
                ctx,
                &theme,
                &state,
                ToggleProps {
                    icon: Some(ICON),
                    variant: ToggleVariant::Outline,
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
            .unwrap();
        semantic_snapshot(toggle.as_mut(), ctx, (300.0, 120.0)).unwrap();
        assert_eq!(toggle.get_base().world_bounds().width(), 38.0);
    });
}
#[test]
fn real_inter_label_and_marker_geometry_match_the_official_installed_recipe() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let state = ToggleState::default();
        let mut toggle = Toggle::build(ctx).unwrap();
        for (style, props, width) in [
            (
                Style::Nova,
                ToggleProps {
                    label: "Default",
                    ..Default::default()
                },
                68.28125,
            ),
            (
                Style::Nova,
                ToggleProps {
                    label: "Outline",
                    variant: ToggleVariant::Outline,
                    ..Default::default()
                },
                69.640625,
            ),
            (
                Style::Nova,
                ToggleProps {
                    label: "Bold text",
                    icon: Some(ICON),
                    icon_position: ToggleIconPosition::InlineStart,
                    ..Default::default()
                },
                96.9375,
            ),
            (
                Style::Nova,
                ToggleProps {
                    label: "Bold text",
                    icon: Some(ICON),
                    icon_position: ToggleIconPosition::InlineEnd,
                    size: ToggleSize::Sm,
                    ..Default::default()
                },
                87.890625,
            ),
            (
                Style::Vega,
                ToggleProps {
                    label: "Bold text",
                    icon: Some(ICON),
                    icon_position: ToggleIconPosition::InlineEnd,
                    size: ToggleSize::Sm,
                    ..Default::default()
                },
                94.9375,
            ),
        ] {
            theme.style.set(style);
            toggle
                .configure(ctx, &theme, &state, props, ToggleEvents::default())
                .unwrap();
            semantic_snapshot(toggle.as_mut(), ctx, (300.0, 120.0)).unwrap();
            assert!(
                (toggle.get_base().world_bounds().width() - width).abs() < 0.04,
                "native {:?} != browser {width}",
                toggle.get_base().world_bounds()
            );
        }
    });
}
#[test]
fn live_pressed_disabled_invalid_and_source_replacement_preserve_toggle_identity() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let state = ToggleState::default();
        let mut toggle = Toggle::build(ctx).unwrap();
        toggle
            .configure(
                ctx,
                &theme,
                &state,
                ToggleProps {
                    label: "Bold",
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
            .unwrap();
        let id = toggle.id();
        let foreground = toggle.foreground();
        state.pressed.set(true);
        state.invalid.set(true);
        let s = semantic_snapshot(toggle.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.pressed, Some(true));
        assert_eq!(node.checked, None);
        assert_eq!(node.selected, None);
        assert_eq!(node.invalid, Some(true));
        assert!(node.invokable);
        state.disabled.set(true);
        let s = semantic_snapshot(toggle.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert!(node.disabled);
        assert!(!node.invokable && !node.focusable);
        assert_eq!(node.pressed, Some(true));
        let next_theme = Theme::default();
        next_theme.motion.set(VisualTransition::Instant);
        let next = ToggleState::default();
        toggle
            .configure(
                ctx,
                &next_theme,
                &next,
                ToggleProps {
                    label: "Next",
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
            .unwrap();
        state.pressed.set(false);
        state.pressed.set(true);
        theme.set_mode(Mode::Dark);
        let s = semantic_snapshot(toggle.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.pressed, Some(false));
        assert!(!node.disabled);
        assert_eq!(toggle.id(), id);
        assert_eq!(foreground.get_val(), next_theme.tokens.get_val().foreground);
        next_theme.set_mode(Mode::Dark);
        assert_eq!(foreground.get_val(), next_theme.tokens.get_val().foreground);
    });
}
#[test]
fn malformed_icon_replacement_keeps_the_old_live_state_and_handlers() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let state = ToggleState::default();
        let mut toggle = Toggle::build(ctx).unwrap();
        toggle
            .configure(
                ctx,
                &theme,
                &state,
                ToggleProps {
                    label: "Original",
                    icon: Some(ICON),
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
            .unwrap();
        assert!(
            toggle
                .configure(
                    ctx,
                    &theme,
                    &ToggleState::default(),
                    ToggleProps {
                        label: "Wrong",
                        icon: Some("broken SVG"),
                        ..Default::default()
                    },
                    ToggleEvents::default()
                )
                .is_err()
        );
        state.pressed.set(true);
        let s = semantic_snapshot(toggle.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Original"));
        assert_eq!(node.pressed, Some(true));
        assert!(node.invokable);
    });
}
#[test]
fn public_recipe_keeps_pressed_hover_and_invalid_focus_states_distinct() {
    let theme = Theme::default();
    let t = theme.tokens.get_val();
    let normal = style::colors(t, ToggleVariant::Default, ToggleVisualState::default());
    assert_eq!(normal.background, gfx_ui_shadcn::gfx_ui::Color::TRANSPARENT);
    let pressed = style::colors(
        t,
        ToggleVariant::Default,
        ToggleVisualState {
            pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(pressed.background, t.muted);
    let invalid = style::colors(
        t,
        ToggleVariant::Outline,
        ToggleVisualState {
            focus_visible: true,
            invalid: true,
            ..Default::default()
        },
    );
    assert_eq!(invalid.border, t.destructive);
    assert_eq!(invalid.ring.a, 51);
    let disabled = style::colors(
        t,
        ToggleVariant::Outline,
        ToggleVisualState {
            hovered: true,
            focus_visible: true,
            disabled: true,
            ..Default::default()
        },
    );
    assert_eq!(disabled.border, t.input);
    assert_eq!(disabled.ring, gfx_ui_shadcn::gfx_ui::Color::TRANSPARENT);
    assert_eq!(
        disabled.background,
        gfx_ui_shadcn::gfx_ui::Color::TRANSPARENT
    );
}
