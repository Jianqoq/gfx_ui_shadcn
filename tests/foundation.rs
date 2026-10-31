use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{Card, CardProps, CardSize},
    gfx_ui::{
        self,
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    separator::{Orientation, Separator},
    style::Style,
    theme::{Mode, Theme, Tokens},
};

#[test]
fn buttons_have_real_named_semantics_and_reactive_disabled_state() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let disabled = StateCell::new(false);
        let mut button = Button::build(ctx).unwrap();
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Save",
                    disabled: Some(&disabled),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let snapshot = semantic_snapshot(&mut *button, ctx, (200.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Save"));
        assert!(!node.disabled);
        assert!(node.focusable);
        disabled.set(true);
        let snapshot = semantic_snapshot(&mut *button, ctx, (200.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert!(node.disabled);
        assert!(!node.focusable);
        assert!(!node.invokable);
    });
}

#[test]
fn all_button_variants_and_sizes_render_without_replacing_their_identity() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut button = Button::build(ctx).unwrap();
        let id = button.id();
        for variant in [
            ButtonVariant::Default,
            ButtonVariant::Outline,
            ButtonVariant::Secondary,
            ButtonVariant::Ghost,
            ButtonVariant::Destructive,
            ButtonVariant::Link,
        ] {
            for size in [
                ButtonSize::Xs,
                ButtonSize::Sm,
                ButtonSize::Default,
                ButtonSize::Lg,
                ButtonSize::IconXs,
                ButtonSize::IconSm,
                ButtonSize::Icon,
                ButtonSize::IconLg,
            ] {
                button
                    .configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: "Test",
                            variant,
                            size,
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )
                    .unwrap();
                semantic_snapshot(&mut *button, ctx, (300.0, 60.0)).unwrap();
                assert_eq!(button.id(), id);
                assert_eq!(
                    button.root.get_size().1,
                    theme.style.get_val().button(size, 10.0).height
                );
            }
        }
    });
}

#[test]
fn icon_only_controls_require_a_name_and_retired_models_cannot_disable_new_models() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let old = StateCell::new(false);
        let new = StateCell::new(false);
        let mut button = Button::build(ctx).unwrap();
        assert!(
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        size: ButtonSize::Icon,
                        ..Default::default()
                    },
                    ButtonEvents::default()
                )
                .is_err()
        );
        for source in [&old, &new] {
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Go",
                        disabled: Some(source),
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
        }
        old.set(true);
        let s = semantic_snapshot(&mut *button, ctx, (200.0, 50.0)).unwrap();
        assert!(
            !s.nodes
                .iter()
                .find(|n| n.role == SemanticRole::Button)
                .unwrap()
                .disabled
        );
    });
}

#[test]
fn style_switching_changes_native_layout_and_dark_mode_preserves_the_control() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut button = Button::build(ctx).unwrap();
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Action",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        semantic_snapshot(&mut *button, ctx, (200.0, 60.0)).unwrap();
        assert_eq!(button.root.get_size().1, 32.0);
        let id = button.id();
        theme.style.set(Style::Vega);
        theme.set_mode(Mode::Dark);
        semantic_snapshot(&mut *button, ctx, (200.0, 60.0)).unwrap();
        assert_eq!(button.root.get_size().1, 36.0);
        assert_eq!(button.id(), id);
        assert_eq!(theme.tokens.get_val().mode, Mode::Dark);
    });
}

#[test]
fn cards_reject_invalid_spacing_and_retain_all_public_parts() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        for spacing in [f32::NAN, f32::INFINITY, -1.0] {
            assert!(
                card.configure(
                    &theme,
                    CardProps {
                        spacing: Some(spacing),
                        ..Default::default()
                    }
                )
                .is_err()
            );
        }
        card.configure(
            &theme,
            CardProps {
                title: "Scheduled reports",
                description: "Weekly snapshots",
                size: CardSize::Sm,
                footer: true,
                action: true,
                ..Default::default()
            },
        )
        .unwrap();
        card.width(px(400.0));
        semantic_snapshot(&mut *card, ctx, (500.0, 400.0)).unwrap();
        assert!(card.header.title.root.get_size().1 > 0.0);
        assert!(card.header.description.root.get_size().1 > 0.0);
        assert!(card.footer.is_visible());
        assert!(card.header.action.is_visible());
    });
}

#[component(hierarchy:root {separator sibling})]
struct SeparatorRow {
    #[child]
    root: Rect,
    #[child]
    separator: Separator,
    #[child]
    sibling: Rect,
}
#[test]
fn vertical_separator_stretches_without_changing_centered_siblings() {
    with_build_context(|ctx| {
        let mut row = SeparatorRow::build(ctx).unwrap();
        row.root
            .width(px(200.0))
            .height(px(80.0))
            .flex_direction(flex_row())
            .align_items(align_center());
        row.separator
            .configure(&Theme::default(), Orientation::Vertical);
        row.sibling.width(px(20.0)).height(px(20.0));
        let snapshot = semantic_snapshot(&mut *row, ctx, (200.0, 80.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Separator)
            .unwrap();
        assert!(!node.focusable && !node.invokable);
        assert_eq!(row.separator.root.get_size().1, 80.0);
        assert_eq!(row.separator.root.get_size().0, 1.0);
        assert_eq!(row.sibling.get_size().1, 20.0);
        assert_eq!(row.sibling.get_taffy_pos().1, 30.0);
    });
}

#[test]
fn official_neutral_tokens_match_the_pinned_source() {
    let light = Tokens::neutral(Mode::Light);
    let dark = Tokens::neutral(Mode::Dark);
    assert_eq!(light.background, gfx_ui::Color::WHITE);
    assert_eq!(light.primary, gfx_ui::Color::rgb(23, 23, 23));
    assert_eq!(dark.background, gfx_ui::Color::rgb(10, 10, 10));
    assert_eq!(dark.border.a, 25);
    assert_eq!(Style::Nova.card_spacing(false), 16.0);
    assert_eq!(Style::Vega.card_spacing(false), 24.0);
}

#[test]
fn small_controls_cap_custom_theme_radius_like_the_official_css() {
    assert_eq!(Style::Nova.button(ButtonSize::Xs, 30.0).radius, 10.0);
    assert_eq!(Style::Nova.button(ButtonSize::Sm, 30.0).radius, 12.0);
    assert_eq!(Style::Vega.button(ButtonSize::Xs, 30.0).radius, 8.0);
    assert_eq!(Style::Vega.button(ButtonSize::Sm, 30.0).radius, 10.0);
}

#[test]
fn card_ring_does_not_consume_layout_and_footer_border_does() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        card.configure(
            &theme,
            CardProps {
                title: "Card",
                footer: true,
                ..Default::default()
            },
        )
        .unwrap();
        card.width(px(400.0));
        card.footer
            .body
            .handle()
            .push_with::<Rect, _>(|body, _| {
                body.height(px(32.0));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *card, ctx, (500.0, 400.0)).unwrap();
        let title = card.header.title.root.get_taffy_pos();
        assert_eq!(
            title,
            (16.0, 16.0),
            "a decorative outer ring must not inset Card content"
        );
        let footer = card.footer.root.get_taffy_pos();
        assert_eq!(
            card.footer.body.get_base().world_bounds().y0 as f32 - footer.1,
            17.0,
            "Nova footer reserves its 1px border before padding"
        );
        assert_eq!(card.footer.root.get_size().1, 65.0);
    });
}

#[test]
fn button_invalid_and_expanded_state_stay_live_and_can_be_cleared() {
    with_build_context(|ctx| {
        let mut button = Button::build(ctx).unwrap();
        let theme = Theme::default();
        let invalid = StateCell::new(true);
        let expanded = StateCell::new(true);
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Options",
                    invalid: Some(&invalid),
                    expanded: Some(&expanded),
                    has_popup: true,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let id = button.id();
        let snapshot = semantic_snapshot(&mut *button, ctx, (200.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.invalid, Some(true));
        assert_eq!(node.expanded, Some(true));
        invalid.set(false);
        expanded.set(false);
        let snapshot = semantic_snapshot(&mut *button, ctx, (200.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.invalid, Some(false));
        assert_eq!(node.expanded, Some(false));
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Save",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let snapshot = semantic_snapshot(&mut *button, ctx, (200.0, 50.0)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Button)
                .unwrap()
                .expanded,
            None
        );
        assert_eq!(button.id(), id);
    });
}

const BUTTON_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="M0 0h24v24H0z" fill="currentColor"/></svg>"#;
#[test]
fn inline_icons_use_the_official_leading_and_trailing_padding() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut button = Button::build(ctx).unwrap();
        for (size, padding) in [
            (ButtonSize::Xs, 6.0),
            (ButtonSize::Sm, 6.0),
            (ButtonSize::Default, 8.0),
            (ButtonSize::Lg, 8.0),
        ] {
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Save",
                        size,
                        leading_icon: Some(BUTTON_ICON),
                        trailing_icon: Some(BUTTON_ICON),
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            semantic_snapshot(&mut *button, ctx, (300.0, 60.0)).unwrap();
            let left =
                button.leading.get_base().world_bounds().x0 as f32 - button.root.get_taffy_pos().0;
            let right = button.root.get_taffy_pos().0 + button.root.get_size().0
                - button.trailing.get_base().world_bounds().x0 as f32
                - button.trailing.get_base().world_bounds().width() as f32;
            assert_eq!(left, padding + 1.0);
            assert_eq!(right, padding + 1.0);
        }
    });
}
#[test]
fn invalid_icon_configuration_preserves_existing_text_and_model_bindings() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let old = StateCell::new(false);
        let mut button = Button::build(ctx).unwrap();
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Save",
                    disabled: Some(&old),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        assert!(
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Delete",
                        leading_icon: Some(BUTTON_ICON),
                        trailing_icon: Some("not an svg"),
                        ..Default::default()
                    },
                    ButtonEvents::default()
                )
                .is_err()
        );
        old.set(true);
        let snapshot = semantic_snapshot(&mut *button, ctx, (300.0, 60.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Save"));
        assert!(node.disabled);
        assert_eq!(button.label.get_buffer().lines[0].text(), "Save");
    });
}
