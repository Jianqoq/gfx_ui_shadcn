use gfx_ui_shadcn::{
    alert::{
        Alert, AlertAction, AlertContext, AlertDescription, AlertProps, AlertState, AlertTextProps,
        AlertTitle, AlertVariant,
    },
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        Brush,
        build::{BuildContext, Widget},
        elements::{DynSlot, Rect, Svg, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, settled_semantic_snapshot, with_build_context},
        text::{TextColorScope, TextStyle},
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    prose::{Paragraph, TextNode},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 9v4m0 4h.01M10.3 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.7 3.86a2 2 0 0 0-3.4 0Z"/></svg>"#;
#[component(hierarchy:root {title description action {button}})]
struct Notice {
    #[child]
    root: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
    #[child]
    action: AlertAction,
    #[child]
    button: Button,
}
impl Notice {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &AlertState,
    ) -> anyhow::Result<()> {
        self.root.configure(
            theme,
            state,
            AlertProps {
                icon: Some(ICON),
                ..Default::default()
            },
        )?;
        self.root.width(px(300.0));
        let scope = self.root.context().clone();
        self.title.configure(ctx, &scope, "Download ready")?;
        self.description
            .configure(ctx, &scope, "Your report is ready.")?;
        self.action.configure(ctx, &scope)?;
        self.button.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Undo",
                size: ButtonSize::Xs,
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        Ok(())
    }
}
#[test]
fn alert_parts_use_the_official_grid_and_action_geometry_without_implicit_focus() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut n = Notice::build(ctx).unwrap();
        n.configure(ctx, &theme, &AlertState::default()).unwrap();
        for (style, height, title_x, title_y, action_y, right) in [
            (Style::Nova, 60.0, 35.0, 9.0, 9.0, 9.0),
            (Style::Vega, 68.0, 43.0, 13.0, 11.0, 13.0),
        ] {
            theme.style.set(style);
            let s = semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
            assert_eq!(n.root.get_base().world_bounds().height(), height);
            let title = n.title.get_base().world_bounds();
            let description = n.description.get_base().world_bounds();
            let action = n.action.get_base().world_bounds();
            assert_eq!((title.x0, title.y0), (title_x, title_y));
            assert_eq!(description.y0, title.y1 + 2.0);
            assert_eq!(action.y0, action_y);
            assert_eq!(300.0 - action.x1, right);
            assert_eq!(
                {
                    let b = n.root.icon.get_base().world_bounds();
                    (b.width(), b.height())
                },
                (16.0, 16.0)
            );
            let alert = s
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Alert)
                .unwrap();
            assert!(!alert.focusable);
            assert!(
                s.nodes
                    .iter()
                    .filter(|node| node.role == SemanticRole::Label)
                    .all(|node| !node.focusable)
            );
            assert_eq!(
                s.nodes
                    .iter()
                    .filter(|node| node.role == SemanticRole::Button)
                    .count(),
                1
            );
        }
    });
}
#[component(hierarchy:root {description})]
struct WrapNotice {
    #[child]
    root: Alert,
    #[child]
    description: AlertDescription,
}

fn alert_description_lines(description: &AlertDescription) -> Vec<String> {
    description
        .text
        .with_prepared_layout(|layout| {
            layout
                .runs()
                .map(|row| {
                    let start = row
                        .glyphs
                        .iter()
                        .map(|glyph| glyph.start)
                        .min()
                        .unwrap_or(0);
                    let end = row
                        .glyphs
                        .iter()
                        .map(|glyph| glyph.end)
                        .max()
                        .unwrap_or(start);
                    row.text[start..end].trim().to_owned()
                })
                .collect()
        })
        .unwrap()
}

#[test]
fn alert_description_wraps_like_the_browser_across_widths_and_themes() {
    let matrix: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/alert-wrap-matrix-browser.json")).unwrap();
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let theme = Theme::new(mode, style);
                let mut notice = WrapNotice::build(ctx).unwrap();
                theme.provide_text_style(ctx, notice.id()).unwrap();
                notice
                    .root
                    .configure(&theme, &AlertState::default(), AlertProps::default())
                    .unwrap();
                let scope = notice.root.context().clone();
                let source = State::new(String::new());
                notice
                    .description
                    .configure(
                        ctx,
                        &scope,
                        AlertTextProps {
                            value: Some(&source),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let owner = notice.description.id();
                let padding_and_border = if style == Style::Nova { 22.0 } else { 34.0 };
                for sample in matrix["samples"].as_array().unwrap() {
                    let text = sample["text"].as_str().unwrap();
                    source.set(text.to_owned());
                    for (viewport, recipe) in [(767.0, "balance"), (768.0, "pretty")] {
                        let Some(expected) = sample[recipe].as_array() else {
                            continue;
                        };
                        let widths = sample["widths"]
                            .as_array()
                            .unwrap_or_else(|| matrix["widths"].as_array().unwrap());
                        assert_eq!(widths.len(), expected.len());
                        for (width, lines) in widths.iter().zip(expected) {
                            let width = width.as_f64().unwrap() as f32;
                            notice.root.width(px(width + padding_and_border));
                            settled_semantic_snapshot(notice.as_mut(), ctx, (viewport, 220.0))
                                .unwrap();
                            assert_eq!(notice.description.id(), owner);
                            assert_eq!(notice.description.text.get_size().0, width);
                            assert_eq!(
                                serde_json::json!(alert_description_lines(&notice.description)),
                                *lines,
                                "{style:?}, {mode:?}, {recipe}, {width}px, {text}"
                            );
                        }
                    }
                }
            });
        }
    }
}

#[test]
fn alert_description_reflows_at_the_viewport_breakpoint_without_replacing_contents() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::new(Mode::Light, Style::Nova);
        let mut notice = WrapNotice::build(ctx).unwrap();
        theme.provide_text_style(ctx, notice.id()).unwrap();
        notice
            .root
            .configure(&theme, &AlertState::default(), AlertProps::default())
            .unwrap();
        notice.root.width(px(190.0));
        let scope = notice.root.context().clone();
        notice
            .description
            .configure(
                ctx,
                &scope,
                "The alert description has enough text to wrap and needs to avoid a short ending.",
            )
            .unwrap();
        let owner = notice.description.id();
        let balanced = [
            "The alert description",
            "has enough text to",
            "wrap and needs to",
            "avoid a short ending.",
        ];
        let pretty = [
            "The alert description",
            "has enough text to wrap",
            "and needs to avoid a",
            "short ending.",
        ];
        // Captured from the actual Nova Alert at 168px content width, with pinned Inter.
        for (viewport, expected) in [(767.0, balanced), (768.0, pretty), (767.0, balanced)] {
            settled_semantic_snapshot(notice.as_mut(), ctx, (viewport, 200.0)).unwrap();
            let lines = alert_description_lines(&notice.description);
            assert_eq!(lines, expected, "viewport width {viewport}");
            assert_eq!(notice.description.text.get_size().0, 168.0);
            assert_eq!(notice.description.id(), owner);
        }
    });
}

#[component(hierarchy:root {authored title description})]
struct AuthoredIconNotice {
    #[child]
    root: Alert,
    #[child]
    authored: DataAttributes<Svg>,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
}

#[test]
fn alert_grid_and_icon_style_follow_the_actual_authored_svg_child() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut notice = AuthoredIconNotice::build(ctx).unwrap();
        notice
            .root
            .configure(&theme, &AlertState::default(), AlertProps::default())
            .unwrap();
        notice.root.width(px(300.0));
        notice.authored.root.data(ICON).unwrap();
        let scope = notice.root.context().clone();
        notice
            .title
            .configure(ctx, &scope, "Download ready")
            .unwrap();
        notice
            .description
            .configure(ctx, &scope, "Your report is ready.")
            .unwrap();
        let icon = notice.authored.id();
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();

        assert!(
            scope.has_icon(),
            "the actual SVG child must participate in the grid selector"
        );
        assert_eq!(ctx.tree.size(icon).unwrap(), (16.0, 16.0));
        assert_eq!(ctx.tree.layout(icon).unwrap().location.y, 9.0);
        assert_eq!(notice.authored.get_base().world_bounds().y0, 11.0);
        assert_eq!(notice.title.get_base().world_bounds().x0, 35.0);

        notice.authored.root.width(px(20.0)).height(px(18.0));
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert_eq!(ctx.tree.size(icon).unwrap(), (20.0, 18.0));
        assert_eq!(notice.title.get_base().world_bounds().x0, 39.0);

        notice.authored.visible(false);
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(
            scope.has_icon(),
            "a display-hidden child is still present for the selector"
        );
        assert_eq!(ctx.tree.size(icon).unwrap(), (0.0, 0.0));
        assert_eq!(
            ctx.tree
                .node(notice.id())
                .unwrap()
                .style()
                .grid_template_columns
                .len(),
            2
        );
        assert!(notice.title.get_base().world_bounds().x0 > 19.0);

        // Retained layout objects can leave the source tree without being destroyed.
        ctx.tree.remove_child(notice.id(), icon).unwrap();
        notice.root.before_compute_layout(ctx, true).unwrap();
        assert!(!scope.has_icon());
    });
}

#[component(hierarchy:root {wrapper {artwork} title description})]
struct NestedIconNotice {
    #[child]
    root: Alert,
    #[child]
    wrapper: Rect,
    #[child]
    artwork: Svg,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
}

#[test]
fn alert_nested_svg_preserves_its_own_layout_without_activating_the_grid() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut notice = NestedIconNotice::build(ctx).unwrap();
        notice
            .root
            .configure(
                &Theme::default(),
                &AlertState::default(),
                AlertProps::default(),
            )
            .unwrap();
        notice.root.width(px(300.0));
        notice.artwork.data(ICON).unwrap();
        notice.artwork.width(px(24.0)).height(px(24.0));
        let scope = notice.root.context().clone();
        notice
            .title
            .configure(ctx, &scope, "Download ready")
            .unwrap();
        notice
            .description
            .configure(ctx, &scope, "Your report is ready.")
            .unwrap();
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();

        assert!(!scope.has_icon());
        assert_eq!(ctx.tree.size(notice.artwork.id()).unwrap(), (24.0, 24.0));
        assert_eq!(notice.artwork.get_base().world_bounds().x0, 11.0);
        assert_eq!(notice.artwork.get_base().world_bounds().y0, 9.0);
        assert_eq!(notice.title.get_base().world_bounds().x0, 11.0);
        assert_eq!(notice.title.get_base().world_bounds().y0, 35.0);
    });
}

#[component(hierarchy:root {wrapper {title {custom_title}} description {first last literal}})]
struct ProseNotice {
    #[child]
    root: Alert,
    #[child]
    wrapper: Rect,
    #[child]
    title: AlertTitle,
    #[child]
    custom_title: Text,
    #[child]
    description: AlertDescription,
    #[child]
    first: Paragraph,
    #[child]
    last: Paragraph,
    #[child]
    literal: TextNode,
}

#[test]
fn alert_prose_inherits_metrics_and_direct_tint_after_attachment() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::LengthPercentageAuto;

    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let theme = Theme::default();
        let state = AlertState::default();
        state.variant.set(AlertVariant::Destructive);
        let mut notice = ProseNotice::build(ctx).unwrap();
        notice
            .root
            .configure(&theme, &state, AlertProps::default())
            .unwrap();
        notice.root.width(px(360.0));
        let scope = notice.root.context().clone();
        notice.title.configure(ctx, &scope, "").unwrap();
        notice.custom_title.text("Inherited title".to_owned());
        notice.first.content.text("First paragraph.".to_owned());
        notice.last.content.text("Last paragraph.".to_owned());
        notice.literal.set_text("Trailing literal text").unwrap();
        let accent = gfx_ui_shadcn::gfx_ui::Color::rgba(24, 86, 120, 1.0);
        ctx.provide_text_style(
            notice.wrapper.id(),
            TextStyle {
                font_size: Some(17.0),
                line_height: Some(25.0.into()),
                color: Some(Brush::Solid(accent)),
                ..Default::default()
            },
        )
        .unwrap();
        let owner = notice.id();
        let description = notice.description.id();
        ctx.tree.remove_child(owner, description).unwrap();
        notice.description.configure(ctx, &scope, "").unwrap();
        ctx.tree.add_child(owner, description).unwrap();

        semantic_snapshot(notice.as_mut(), ctx, (360.0, 220.0)).unwrap();
        let title_color = ctx
            .text_color_reader(notice.custom_title.id(), TextColorScope::Ancestors)
            .unwrap();
        let color = ctx
            .text_color_reader(notice.first.content.id(), TextColorScope::Ancestors)
            .unwrap();
        assert_eq!(*title_color.source().get_ref(), Some(Brush::Solid(accent)));
        assert_eq!(notice.custom_title.get_font_size(), 17.0);
        assert_eq!(notice.custom_title.get_line_height(), 25.0);
        assert_eq!(notice.first.content.get_font_size(), 14.0);
        assert_eq!(notice.first.content.get_line_height(), 20.0);
        assert_eq!(
            *color.source().get_ref(),
            Some(Brush::Solid(scope.description_color().get_val()))
        );
        assert_eq!(
            ctx.tree
                .taffy_style(notice.first.id())
                .unwrap()
                .margin
                .bottom,
            LengthPercentageAuto::length(16.0)
        );
        assert_eq!(
            ctx.tree
                .taffy_style(notice.last.id())
                .unwrap()
                .margin
                .bottom,
            LengthPercentageAuto::length(0.0)
        );

        state.variant.set(AlertVariant::Default);
        color.prepare(ctx).unwrap();
        assert_eq!(
            *color.source().get_ref(),
            Some(Brush::Solid(scope.muted_foreground().get_val()))
        );
        state.variant.set(AlertVariant::Destructive);
        ctx.tree
            .add_child(notice.wrapper.id(), description)
            .unwrap();
        settled_semantic_snapshot(notice.as_mut(), ctx, (360.0, 220.0)).unwrap();
        color.prepare(ctx).unwrap();
        assert_eq!(
            *color.source().get_ref(),
            Some(Brush::Solid(scope.muted_foreground().get_val()))
        );
        ctx.tree.add_child(owner, description).unwrap();
        settled_semantic_snapshot(notice.as_mut(), ctx, (360.0, 220.0)).unwrap();
        color.prepare(ctx).unwrap();
        assert_eq!(
            *color.source().get_ref(),
            Some(Brush::Solid(scope.description_color().get_val()))
        );
    });
}

#[test]
fn live_variant_theme_and_root_replacement_keep_part_identity_and_retire_old_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = AlertState::default();
        let mut n = Notice::build(ctx).unwrap();
        n.configure(ctx, &theme, &state).unwrap();
        let ids = (n.root.id(), n.title.id(), n.description.id(), n.button.id());
        let scope = n.root.context().clone();
        state.variant.set(AlertVariant::Destructive);
        assert_eq!(
            scope.foreground().get_val(),
            theme.tokens.get_val().destructive
        );
        assert_eq!(scope.description_color().get_val(), {
            let mut c = theme.tokens.get_val().destructive;
            c.a = 230;
            c
        });
        theme.set_mode(Mode::Dark);
        assert_eq!(
            scope.foreground().get_val(),
            theme.tokens.get_val().destructive
        );
        let next = Theme::default();
        let new_state = AlertState::default();
        n.root
            .configure(&next, &new_state, AlertProps::default())
            .unwrap();
        n.root.width(px(300.0));
        state.variant.set(AlertVariant::Default);
        state.variant.set(AlertVariant::Destructive);
        theme.set_mode(Mode::Light);
        assert_eq!(
            scope.foreground().get_val(),
            next.tokens.get_val().card_foreground
        );
        assert!(!scope.has_icon());
        new_state.variant.set(AlertVariant::Destructive);
        assert_eq!(
            scope.foreground().get_val(),
            next.tokens.get_val().destructive
        );
        semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(scope.has_action());
        assert_eq!(
            ids,
            (n.root.id(), n.title.id(), n.description.id(), n.button.id())
        );
        assert_eq!(n.title.get_base().world_bounds().x0, 11.0);
    });
}
#[test]
fn a_foreign_alert_context_cannot_replace_live_parts_even_with_the_same_numeric_owner() {
    with_build_context(|ctx| {
        let mut notice = Notice::build(ctx).unwrap();
        notice
            .configure(ctx, &Theme::default(), &AlertState::default())
            .unwrap();
        with_build_context(|other| {
            let foreign = Notice::build(other).unwrap();
            assert_eq!(notice.id(), foreign.id());
            let scope = foreign.root.context();
            assert!(notice.title.configure(ctx, scope, "Foreign title").is_err());
            assert!(
                notice
                    .description
                    .configure(ctx, scope, "Foreign description")
                    .is_err()
            );
            assert!(notice.action.configure(ctx, scope).is_err());
        });
        let snapshot = semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        for name in ["Download ready", "Your report is ready.", "Undo"] {
            assert!(
                snapshot
                    .nodes
                    .iter()
                    .any(|node| node.name.as_deref() == Some(name))
            );
        }
    });
}

#[test]
fn live_text_replacement_empty_text_and_custom_children_preserve_the_composed_parts() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut n = Notice::build(ctx).unwrap();
        n.configure(ctx, &theme, &AlertState::default()).unwrap();
        let old = State::new("First title".to_owned());
        let next = State::new("Second title".to_owned());
        let scope = n.root.context().clone();
        let id = n.title.text.id();
        n.title
            .configure(
                ctx,
                &scope,
                AlertTextProps {
                    value: Some(&old),
                    ..Default::default()
                },
            )
            .unwrap();
        let s = semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(
            s.nodes
                .iter()
                .any(|node| node.name.as_deref() == Some("First title"))
        );
        n.title
            .configure(
                ctx,
                &scope,
                AlertTextProps {
                    value: Some(&next),
                    custom: true,
                    ..Default::default()
                },
            )
            .unwrap();
        old.set("Retired".into());
        next.set("Updated".into());
        let s = semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(
            s.nodes
                .iter()
                .any(|node| node.name.as_deref() == Some("Updated"))
        );
        assert!(
            !s.nodes
                .iter()
                .any(|node| node.name.as_deref() == Some("Retired"))
        );
        next.set(String::new());
        semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(!n.title.text.is_visible());
        assert!(n.title.content.is_visible());
        assert_eq!(n.title.text.id(), id);
    });
}
#[test]
fn invalid_icon_replacements_leave_the_old_live_model_intact() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = AlertState::default();
        let mut n = Notice::build(ctx).unwrap();
        n.configure(ctx, &theme, &state).unwrap();
        let scope = n.root.context().clone();
        let id = n.root.icon.id();
        assert!(
            n.root
                .configure(
                    &theme,
                    &AlertState::default(),
                    AlertProps {
                        icon: Some("broken svg"),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        for size in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0] {
            assert!(
                n.root
                    .configure(
                        &theme,
                        &AlertState::default(),
                        AlertProps {
                            icon_size: size,
                            ..Default::default()
                        }
                    )
                    .is_err()
            );
        }
        state.variant.set(AlertVariant::Destructive);
        assert_eq!(
            scope.foreground().get_val(),
            theme.tokens.get_val().destructive
        );
        assert!(scope.has_icon());
        assert_eq!(n.root.icon.id(), id);
        semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
    });
}
#[component(hierarchy:root {button})]
struct ActionButton {
    #[child]
    root: AlertAction,
    #[child]
    button: Button,
}
impl ActionButton {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        scope: &AlertContext,
    ) -> anyhow::Result<()> {
        self.root.configure(ctx, scope)?;
        self.button.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Undo",
                size: ButtonSize::Xs,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        Ok(())
    }
}
#[component(hierarchy:root {title slot})]
struct DynamicNotice {
    #[child]
    root: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    slot: DynSlot,
}
#[test]
fn dynamic_action_removal_restores_padding_even_when_the_alert_owner_is_retained() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut n = DynamicNotice::build(ctx).unwrap();
        n.root
            .configure(&theme, &AlertState::default(), AlertProps::default())
            .unwrap();
        n.root.width(px(300.0));
        let scope = n.root.context().clone();
        n.title.configure(ctx, &scope, "Queued action").unwrap();
        n.slot.position(absolute()).inset(px(0.0));
        let handle = n.slot.handle();
        let t = theme.clone();
        let context = scope.clone();
        handle
            .set_with::<ActionButton, _>(move |action, c| Ok(action.configure(c, &t, &context)?))
            .unwrap();
        settled_semantic_snapshot(n.as_mut(), ctx, (300.0, 120.0)).unwrap();
        assert!(scope.has_action());
        assert_eq!(n.title.get_base().world_bounds().width(), 216.0);
        handle.clear().unwrap();
        settled_semantic_snapshot(n.as_mut(), ctx, (300.0, 120.0)).unwrap();
        assert!(!scope.has_action());
        assert_eq!(n.title.get_base().world_bounds().width(), 278.0);
    });
}

#[component(hierarchy:root {title description})]
struct PlainNotice {
    #[child]
    root: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
}
#[test]
fn long_alert_text_wraps_inside_its_real_grid_column() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut n = PlainNotice::build(ctx).unwrap();
        n.root
            .configure(
                &theme,
                &AlertState::default(),
                AlertProps {
                    icon: Some(ICON),
                    ..Default::default()
                },
            )
            .unwrap();
        n.root.width(px(472.0));
        let scope = n.root.context().clone();
        n.title
            .configure(ctx, &scope, "Check your configuration")
            .unwrap();
        n.description.configure(ctx,&scope,"The selected history range includes dates without data. Review the configuration before starting a new replay.").unwrap();
        for (style, width, height) in [(Style::Nova, 426.0, 80.0), (Style::Vega, 412.0, 88.0)] {
            theme.style.set(style);
            semantic_snapshot(n.as_mut(), ctx, (472.0, 300.0)).unwrap();
            assert_eq!(n.description.get_base().world_bounds().width(), width);
            assert_eq!(n.description.get_base().world_bounds().height(), 40.0);
            assert_eq!(n.root.get_base().world_bounds().height(), height);
        }
    });
}

#[component(hierarchy:root {title wrapper {marker}})]
struct AuthoredSlotNotice {
    #[child]
    root: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    wrapper: Rect,
    #[child]
    marker: DataAttributes<Rect>,
}

#[test]
fn authored_action_slot_reserves_padding_and_tracks_live_attributes() {
    with_build_context(|ctx| {
        let mut notice = AuthoredSlotNotice::build(ctx).unwrap();
        notice
            .root
            .configure(
                &Theme::default(),
                &AlertState::default(),
                AlertProps::default(),
            )
            .unwrap();
        notice.root.width(px(300.0));
        let scope = notice.root.context().clone();
        notice
            .title
            .configure(ctx, &scope, "Authored action")
            .unwrap();
        notice.wrapper.visible(false);
        let attributes = State::new(Attributes::default().with("slot", "alert-action"));
        notice.marker.configure(ctx, &attributes).unwrap();
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(scope.has_action());
        assert_eq!(notice.title.get_base().world_bounds().width(), 216.0);

        attributes.set(Attributes::default().with("slot", "other"));
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(!scope.has_action());
        assert_eq!(notice.title.get_base().world_bounds().width(), 278.0);

        attributes.set(Attributes::default().with("slot", "alert-action"));
        semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        let elsewhere = Rect::build(ctx).unwrap();
        ctx.tree
            .add_child(elsewhere.id(), notice.marker.id())
            .unwrap();
        notice.root.before_compute_layout(ctx, true).unwrap();
        assert!(!scope.has_action());
    });
}

#[component(hierarchy:root {title slot description})]
struct LateRefreshNotice {
    #[child]
    root: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    slot: DynSlot,
    #[child]
    description: AlertDescription,
}

#[test]
fn queued_authored_action_mount_and_removal_share_the_same_settled_frame_as_padding() {
    with_build_context(|ctx| {
        let mut notice = LateRefreshNotice::build(ctx).unwrap();
        notice
            .root
            .configure(
                &Theme::default(),
                &AlertState::default(),
                AlertProps::default(),
            )
            .unwrap();
        notice.root.width(px(300.0));
        let scope = notice.root.context().clone();
        notice
            .title
            .configure(ctx, &scope, "Queued custom slot")
            .unwrap();
        // The description visits the selector after the slot commits, before the global check.
        // Its refresh must not hide the fact that the Alert already consumed the old padding.
        notice
            .description
            .configure(ctx, &scope, "After the slot")
            .unwrap();
        notice.slot.position(absolute()).inset(px(0.0));
        settled_semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert_eq!(notice.title.get_base().world_bounds().width(), 278.0);

        let slot = notice.slot.handle();
        slot.set_with::<DataAttributes<Rect>, _>(|child, ctx| {
            child.configure(
                ctx,
                &State::new(Attributes::default().with("slot", "alert-action")),
            )?;
            child.visible(false);
            Ok(())
        })
        .unwrap();
        settled_semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(scope.has_action());
        assert_eq!(notice.title.get_base().world_bounds().width(), 216.0);

        slot.clear().unwrap();
        settled_semantic_snapshot(notice.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(!scope.has_action());
        assert_eq!(notice.title.get_base().world_bounds().width(), 278.0);
    });
}

#[component(hierarchy:layout {notice})]
struct DirectionNotice {
    #[child]
    layout: LayoutDirectionProvider<Rect>,
    #[child]
    notice: Notice,
}

#[test]
fn rtl_alert_mirrors_grid_columns_and_keeps_the_action_at_the_physical_right() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            ctx.default_font = FONT_FAMILY;
            let mut view = DirectionNotice::build(ctx).unwrap();
            let direction = StateCell::new(LayoutDirection::Ltr);
            view.layout.configure(ctx, &direction).unwrap();
            view.layout.width(px(472.0));
            view.notice
                .configure(ctx, &Theme::new(Mode::Light, style), &AlertState::default())
                .unwrap();
            view.notice.root.width(px(472.0));
            let ids = (
                view.notice.title.id(),
                view.notice.root.icon.id(),
                view.notice.action.id(),
            );
            let (leading, title_ltr, width, inset) = if style == Style::Nova {
                (11.0, 35.0, 364.0, 9.0)
            } else {
                (17.0, 43.0, 356.0, 13.0)
            };
            for flow in [
                LayoutDirection::Ltr,
                LayoutDirection::Rtl,
                LayoutDirection::Ltr,
            ] {
                direction.set_if_changed(flow);
                settled_semantic_snapshot(view.as_mut(), ctx, (472.0, 140.0)).unwrap();
                let rtl = flow == LayoutDirection::Rtl;
                let icon = view.notice.root.icon.get_base().world_bounds();
                let title = view.notice.title.get_base().world_bounds();
                let action = view.notice.action.get_base().world_bounds();
                assert_eq!(
                    icon.x0,
                    if rtl { 383.0 } else { leading },
                    "{style:?} {flow:?} icon"
                );
                assert_eq!(title.x0, if rtl { leading } else { title_ltr });
                assert_eq!(title.width(), width);
                assert_eq!(472.0 - action.x1, inset);
                assert_eq!(
                    ids,
                    (
                        view.notice.title.id(),
                        view.notice.root.icon.id(),
                        view.notice.action.id()
                    )
                );
            }

            view.notice.root.layout_direction(LayoutDirection::Ltr);
            direction.set(LayoutDirection::Rtl);
            settled_semantic_snapshot(view.as_mut(), ctx, (472.0, 140.0)).unwrap();
            assert_eq!(view.notice.root.icon.get_base().world_bounds().x0, leading);
        });
    }
}

#[test]
fn hidden_mounted_actions_keep_the_source_structural_padding_rule() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = AlertState::default();
        let mut n = Notice::build(ctx).unwrap();
        n.configure(ctx, &theme, &state).unwrap();
        let scope = n.root.context().clone();
        n.action.configure(ctx, &scope).unwrap();
        n.action.visible(false);
        let snapshot = semantic_snapshot(n.as_mut(), ctx, (300.0, 140.0)).unwrap();
        assert!(scope.has_action());
        assert_eq!(n.title.get_base().world_bounds().width(), 192.0);
        assert!(
            !snapshot
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Button)
        );
    });
}
#[test]
fn rejected_action_construction_retires_membership_before_returning_the_frame_error() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut n = DynamicNotice::build(ctx).unwrap();
        n.root
            .configure(&theme, &AlertState::default(), AlertProps::default())
            .unwrap();
        n.root.width(px(300.0));
        n.slot.position(absolute()).inset(px(0.0));
        let scope = n.root.context().clone();
        n.title.configure(ctx, &scope, "Rejected action").unwrap();
        let t = theme.clone();
        let context = scope.clone();
        n.slot
            .handle()
            .set_with::<ActionButton, _>(move |part, c| {
                part.configure(c, &t, &context)?;
                Err(anyhow::anyhow!("rejected action proposal").into())
            })
            .unwrap();
        assert!(semantic_snapshot(n.as_mut(), ctx, (300.0, 120.0)).is_err());
        assert!(
            !scope.has_action(),
            "rejected queued content retained Alert padding membership"
        );
    });
}

#[component(hierarchy:outer {inner {title} description})]
struct AlertSelectors {
    #[child]
    outer: Alert,
    #[child]
    inner: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    description: DataAttributes<AlertDescription>,
}

#[test]
fn nested_alert_title_matches_any_physical_alert_group_with_an_icon() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::GridPlacement;

    with_build_context(|ctx| {
        let mut notice = AlertSelectors::build(ctx).unwrap();
        let theme = Theme::default();
        let state = AlertState::default();
        let scope = notice.inner.context().clone();
        notice
            .inner
            .configure(&theme, &state, AlertProps::default())
            .unwrap();
        notice.title.configure(ctx, &scope, "Inner title").unwrap();
        let owner = notice.title.id();

        // The installed group selector matches :has(>svg) on any Alert ancestor.
        // A nearer iconless Alert is still the layout parent and does not hide the outer match.
        for (icon, expected) in [
            (None, GridPlacement::Auto),
            (Some(ICON), GridPlacement::Line(2.into())),
            (None, GridPlacement::Auto),
        ] {
            notice
                .outer
                .configure(
                    &theme,
                    &state,
                    AlertProps {
                        icon,
                        ..Default::default()
                    },
                )
                .unwrap();
            settled_semantic_snapshot(notice.as_mut(), ctx, (360.0, 220.0)).unwrap();
            assert_eq!(
                ctx.tree.taffy_style(owner).unwrap().grid_column.start,
                expected
            );
            assert_eq!(notice.title.id(), owner);
        }
    });
}

#[test]
fn destructive_alert_description_tint_requires_the_effective_direct_slot() {
    with_build_context(|ctx| {
        let mut notice = AlertSelectors::build(ctx).unwrap();
        let theme = Theme::default();
        let state = AlertState {
            variant: StateCell::new(AlertVariant::Destructive),
        };
        let scope = notice.outer.context().clone();
        notice
            .outer
            .configure(&theme, &state, AlertProps::default())
            .unwrap();
        notice
            .description
            .root
            .configure(ctx, &scope, "Check the source first.")
            .unwrap();
        let attributes = State::new(Attributes::default());
        notice.description.configure(ctx, &attributes).unwrap();

        let owner = notice.description.id();
        let tint = scope.description_color().get_val();
        let muted = scope.muted_foreground().get_val();
        assert_ne!(tint, muted);
        let color = ctx
            .text_color_reader(notice.description.root.text.id(), TextColorScope::Ancestors)
            .unwrap();
        for (declaration, expected) in [
            (Attributes::default(), tint),
            (Attributes::default().with("slot", "note"), muted),
            (Attributes::default().without("slot"), muted),
            (
                Attributes::default().with("slot", "alert-description"),
                tint,
            ),
            (Attributes::default(), tint),
        ] {
            attributes.set(declaration);
            settled_semantic_snapshot(notice.as_mut(), ctx, (360.0, 220.0)).unwrap();
            color.prepare(ctx).unwrap();
            assert_eq!(*color.source().get_ref(), Some(Brush::Solid(expected)));
            assert_eq!(notice.description.id(), owner);
        }
    });
}

#[component(hierarchy:alert {direct {text} nested})]
struct AuthoredDescriptionSlot {
    #[child]
    alert: Alert,
    #[child]
    direct: DataAttributes<Rect>,
    #[child]
    text: Text,
    #[child]
    nested: LateSlotChange,
}

#[component(hierarchy:root,prepare:prepare)]
struct LateSlotChange {
    #[child]
    root: Rect,
    #[default(None)]
    pending: Option<(State<Attributes>, Attributes)>,
}

impl LateSlotChange {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        if let Some((source, values)) = self.pending.take() {
            source.set(values);
        }
        Ok(())
    }
}

#[test]
fn generic_description_slot_inherits_destructive_tint_without_replacing_authored_color() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = AlertState::default();
        let mut notice = AuthoredDescriptionSlot::build(ctx).unwrap();
        notice
            .alert
            .configure(&theme, &state, AlertProps::default())
            .unwrap();
        let owner = notice.direct.id();
        let alert = notice.alert.id();
        let scope = notice.alert.context().clone();
        let attributes = State::new(Attributes::default().with("slot", "alert-description"));
        notice.direct.configure(ctx, &attributes).unwrap();
        notice
            .text
            .text("Check this connection.".to_owned())
            .font_size(17.0);
        let reading = ctx
            .text_color_reader(notice.text.id(), TextColorScope::Ancestors)
            .unwrap();

        let color = |notice: &mut AuthoredDescriptionSlot, ctx: &mut BuildContext| {
            settled_semantic_snapshot(notice, ctx, (360.0, 200.0)).unwrap();
            reading.prepare(ctx).unwrap();
            assert_eq!(notice.direct.id(), owner);
            assert_eq!(notice.text.get_font_size(), 17.0);
            reading.source().get_ref().clone()
        };
        assert_eq!(
            color(notice.as_mut(), ctx),
            Some(Brush::Solid(scope.foreground().get_val()))
        );

        state.variant.set(AlertVariant::Destructive);
        let tint = scope.description_color().get_val();
        let foreground = scope.foreground().get_val();
        assert_ne!(tint, foreground);
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(tint)));

        attributes.set(Attributes::default().without("slot"));
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(foreground)));
        attributes.set(Attributes::default().with("slot", "alert-description"));
        ctx.tree.add_child(notice.nested.id(), owner).unwrap();
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(foreground)));
        ctx.tree.add_child(alert, owner).unwrap();
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(tint)));

        // A descendant can publish new attributes after the Alert has prepared.
        // The same committed frame must withdraw the old paint recipe.
        notice.nested.pending = Some((attributes.clone(), Attributes::default().without("slot")));
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(foreground)));
        attributes.set(Attributes::default().with("slot", "alert-description"));
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(tint)));

        let authored = gfx_ui_shadcn::gfx_ui::Color::rgba(24, 86, 120, 1.0);
        ctx.provide_text_style(
            owner,
            TextStyle {
                color: Some(Brush::Solid(authored)),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(color(notice.as_mut(), ctx), Some(Brush::Solid(authored)));
    });
}

#[test]
fn variant_observers_see_one_coherent_title_and_description_palette() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = AlertState::default();
        let mut root = Alert::build(ctx).unwrap();
        root.configure(&theme, &state, AlertProps::default())
            .unwrap();
        let scope = root.context().clone();
        let observed = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let rows = observed.clone();
        let description = scope.description_color();
        let _watch = scope
            .foreground()
            .watch(move |foreground| rows.borrow_mut().push((foreground, description.get_val())));
        state.variant.set(AlertVariant::Destructive);
        let mut expected = theme.tokens.get_val().destructive;
        expected.a = 230;
        assert_eq!(
            *observed.borrow(),
            [(theme.tokens.get_val().destructive, expected)]
        );
    });
}
