use gfx_ui_shadcn::{
    alert_dialog::*,
    gfx_ui::{
        build::Widget,
        elements::{Rect, Svg, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::px,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        text::{TextStyle, TextWrapStyle},
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_INTER, Theme},
};
#[path = "../examples/support/alert_dialog_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

#[test]
fn composed_alert_text_keeps_the_popup_relations_and_actionable_link_across_resize() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut alert: Box<AlertDialog> = AlertDialog::build(ctx).unwrap();
        let phase = State::new(String::new());
        let actions = StateCell::new(0);
        alert
            .configure::<fixture::Rich, _>(
                ctx,
                &theme,
                &AlertDialogState::new(true),
                AlertDialogProps::default(),
                AlertDialogEvents::default(),
                move |body, ctx, context| body.configure(ctx, context, &phase, &actions),
            )
            .unwrap();
        let mut identity = None;
        for (style, width) in [(Style::Nova, 960.0), (Style::Vega, 480.0)] {
            theme.style.set(style);
            let scene = frames::idle(alert.as_mut(), ctx, (width, 720.0)).unwrap();
            let popup = scene.unique_node_by_automation_id("content").unwrap();
            let heading = scene.unique_node_by_automation_id("title").unwrap();
            let description = scene.unique_node_by_automation_id("description").unwrap();
            let link = scene
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Link)
                .unwrap();
            assert_eq!(heading.role, SemanticRole::Heading);
            assert_eq!(description.role, SemanticRole::Paragraph);
            assert_eq!(popup.labelled_by, [heading.id]);
            assert_eq!(popup.described_by, [description.id]);
            assert_eq!(heading.name.as_deref(), Some("Are you absolutely sure?"));
            assert_eq!(
                description.name.as_deref(),
                Some("Read the removal policy before you continue.")
            );
            assert_eq!(link.name.as_deref(), Some("removal policy"));
            assert!(link.focusable && link.invokable);
            assert!(heading.bounds.height > 0.0 && description.bounds.height > 0.0);
            let ids = (heading.id, description.id, link.id);
            assert_eq!(*identity.get_or_insert(ids), ids);
        }
    });
}

#[test]
fn sizes_roles_styles_and_live_media_structure_match_the_pinned_alert_dialog_without_generated_close()
 {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let state = AlertDialogState::new(true);
        let size = StateCell::new(AlertDialogSize::Default);
        let phase = State::new(String::new());
        let actions = StateCell::new(0);
        let media_id = StateCell::new(None);
        let observed = media_id.clone();
        let mut root: Box<AlertDialog> = AlertDialog::build(ctx).unwrap();
        root.configure::<fixture::Media, _>(
            ctx,
            &theme,
            &state,
            AlertDialogProps {
                size_source: Some(&size),
                ..Default::default()
            },
            AlertDialogEvents::default(),
            move |body, ctx, context| {
                observed.set(Some(body.media.id()));
                body.configure(ctx, context, &phase, &actions)
            },
        )
        .unwrap();
        let first = frames::idle(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let identity = first.unique_node_by_automation_id("title").unwrap().id;
        for style in [Style::Nova, Style::Vega] {
            theme.style.set(style);
            for (small, expected) in [
                (false, if style == Style::Nova { 384.0 } else { 512.0 }),
                (true, 320.0),
            ] {
                size.set(if small {
                    AlertDialogSize::Sm
                } else {
                    AlertDialogSize::Default
                });
                let snapshot = frames::idle(&mut *root, ctx, (960.0, 720.0)).unwrap();
                let popup = snapshot.unique_node_by_automation_id("content").unwrap();
                assert_eq!(popup.role, SemanticRole::AlertDialog);
                assert_eq!(
                    ctx.tree.size(root.context().popup_id().unwrap()).unwrap().0,
                    expected
                );
                assert_eq!(
                    snapshot.unique_node_by_automation_id("title").unwrap().id,
                    identity
                );
                assert_eq!(
                    ctx.tree.size(media_id.get_val().unwrap()).unwrap().0,
                    if style == Style::Nova { 40.0 } else { 64.0 }
                );
                assert_eq!(
                    snapshot
                        .nodes
                        .iter()
                        .filter(|n| n.role == SemanticRole::Button)
                        .count(),
                    2,
                    "AlertDialog never invents a close action"
                );
            }
        }
    });
}
#[test]
fn standalone_content_uses_320px_at_the_narrow_breakpoint_and_keeps_its_context_sources_replaceable()
 {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let viewport = StateCell::new((480.0, 720.0));
        let small = StateCell::new(AlertDialogSize::Default);
        let progress = StateCell::new(1.0);
        let mut content: Box<AlertDialogContent> = AlertDialogContent::build(ctx).unwrap();
        content
            .configure(
                ctx,
                &theme,
                AlertDialogContentProps {
                    viewport: Some(&viewport),
                    size_source: Some(&small),
                    progress: Some(&progress),
                    ..Default::default()
                },
            )
            .unwrap();
        for (style, width, size, expected) in [
            (Style::Nova, 480.0, AlertDialogSize::Default, 320.0),
            (Style::Nova, 640.0, AlertDialogSize::Default, 384.0),
            (Style::Vega, 640.0, AlertDialogSize::Default, 512.0),
            (Style::Vega, 960.0, AlertDialogSize::Sm, 320.0),
        ] {
            theme.style.set(style);
            viewport.set((width, 720.0));
            small.set(size);
            let snapshot = semantic_snapshot(&mut *content, ctx, (width, 720.0)).unwrap();
            let popup = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::AlertDialog)
                .unwrap();
            assert_eq!(popup.bounds.width, expected);
            assert_eq!(
                snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Button)
                    .count(),
                0
            );
            let extent = content.root.root.content.popup.get_size();
            for p in [0.0, 0.5, 1.0] {
                progress.set(p);
                semantic_snapshot(&mut *content, ctx, (width, 720.0)).unwrap();
                assert_eq!(content.root.root.content.popup.get_size(), extent);
                // Shared Dialog presentation preserves policy throughout motion, including
                // the Alert variant; progress must never toggle caller-owned fitting permission.
                assert!(
                    content.popup_mut().get_base().pixel_snap_scope_enabled(),
                    "fractional motion must preserve descendant fitting permission"
                );
            }
        }
    });
}
#[test]
fn controlled_and_canceled_alert_proposals_do_not_mount_and_cancel_defaults_to_outline() {
    assert_eq!(
        AlertDialogCancelProps::new("Cancel").button.variant,
        gfx_ui_shadcn::button::ButtonVariant::Outline
    );
    with_build_context(|ctx| {
        for controlled in [false, true] {
            let state = if controlled {
                AlertDialogState::controlled(StateCell::new(false))
            } else {
                AlertDialogState::default()
            };
            let mut root: Box<AlertDialog> = AlertDialog::build(ctx).unwrap();
            root.configure::<Text, _>(
                ctx,
                &Theme::default(),
                &state,
                AlertDialogProps::default(),
                AlertDialogEvents::new(move |_, event| {
                    if !controlled {
                        event.cancel();
                    }
                    Ok(())
                }),
                |_, _, _| panic!("unowned alert body must not mount"),
            )
            .unwrap();
            root.context().open(None).unwrap();
            frames::idle(&mut *root, ctx, (960.0, 720.0)).unwrap();
            assert!(!state.open.get_val());
            assert!(root.context().popup_id().is_none());
        }
    });
}

#[test]
fn an_alert_header_without_media_keeps_the_title_in_its_first_column() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let title_id = StateCell::new(None);
        let output = title_id.clone();
        let mut root: Box<AlertDialog> = AlertDialog::build(ctx).unwrap();
        root.configure::<fixture::Plain, _>(
            ctx,
            &Theme::default(),
            &AlertDialogState::new(true),
            AlertDialogProps::default(),
            AlertDialogEvents::default(),
            move |body, ctx, context| {
                output.set(Some(body.title.id()));
                body.configure(ctx, context, &State::new(String::new()), &StateCell::new(0))
            },
        )
        .unwrap();
        let snapshot = frames::idle(&mut *root, ctx, (960.0, 720.0)).unwrap();
        assert!(snapshot.unique_node_by_automation_id("media").is_none());
        assert_eq!(
            ctx.tree
                .layout(title_id.get_val().unwrap())
                .unwrap()
                .location
                .x,
            0.0
        );
    });
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {footer {first second}})]
struct WideActions {
    #[child]
    root: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    footer: AlertDialogFooter,
    #[child]
    first: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    second: gfx_ui_shadcn::gfx_ui::elements::Rect,
}
#[test]
fn small_footer_equal_tracks_do_not_grow_to_a_long_actions_min_content_width() {
    use gfx_ui_shadcn::gfx_ui::{layout::StyleExt, prelude::*};
    with_build_context(|ctx| {
        let mut content: Box<AlertDialogContent<WideActions>> =
            AlertDialogContent::build(ctx).unwrap();
        content
            .configure(
                ctx,
                &Theme::default(),
                AlertDialogContentProps {
                    size: AlertDialogSize::Sm,
                    viewport: Some(&StateCell::new((480.0, 720.0))),
                    progress: Some(&StateCell::new(1.0)),
                    ..Default::default()
                },
            )
            .unwrap();
        let body = &mut content.root.root.content.body;
        body.footer
            .configure(ctx, &Theme::default(), AlertDialogPartProps::default())
            .unwrap();
        body.first.width(px(240.0)).height(px(20.0));
        body.second.width(px(20.0)).height(px(20.0));
        let (first, second) = (body.first.id(), body.second.id());
        frames::idle(&mut *content, ctx, (480.0, 720.0)).unwrap();
        let first = ctx.tree.layout(first).unwrap();
        let second = ctx.tree.layout(second).unwrap();
        // Tailwind grid-cols-2 is repeat(2,minmax(0,1fr)), not minmax(auto,1fr).
        assert_eq!(second.location.x - first.location.x, 148.0);
    });
}

fn description_rows(description: &AlertDialogDescription) -> Vec<String> {
    description
        .root
        .with_prepared_layout(|layout| {
            layout
                .runs()
                .map(|row| {
                    let first = row
                        .glyphs
                        .iter()
                        .map(|glyph| glyph.start)
                        .min()
                        .unwrap_or(0);
                    let last = row
                        .glyphs
                        .iter()
                        .map(|glyph| glyph.end)
                        .max()
                        .unwrap_or(first);
                    row.text[first..last].trim().to_owned()
                })
                .collect()
        })
        .unwrap()
}

#[test]
fn alert_dialog_description_uses_the_owning_viewport_for_wrapping_without_replacing_the_text() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut description = AlertDialogDescription::build(ctx).unwrap();
        let source =
            "The alert description has enough text to wrap and needs to avoid a short ending.";
        description
            .configure(ctx, &theme, source, AlertDialogPartProps::default())
            .unwrap();
        description.root.width(px(168.0));
        let id = description.id();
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
        for (viewport, expected) in [(768.0, pretty), (767.0, balanced), (768.0, pretty)] {
            frames::idle(description.as_mut(), ctx, (viewport, 300.0)).unwrap();
            assert_eq!(
                description_rows(&description),
                expected,
                "{viewport}px viewport"
            );
            assert_eq!(description.id(), id);
            assert_eq!(description.root.get_size().0, 168.0);
        }

        let embedded = StateCell::new(767.0);
        description
            .configure(
                ctx,
                &theme,
                source,
                AlertDialogPartProps {
                    viewport_width: Some(&embedded),
                },
            )
            .unwrap();
        frames::idle(description.as_mut(), ctx, (960.0, 300.0)).unwrap();
        assert_eq!(description_rows(&description), balanced);
        embedded.set(768.0);
        frames::idle(description.as_mut(), ctx, (480.0, 300.0)).unwrap();
        assert_eq!(description_rows(&description), pretty);
        ctx.provide_text_style(
            id,
            TextStyle {
                wrap_style: Some(TextWrapStyle::Auto),
                ..Default::default()
            },
        )
        .unwrap();
        frames::idle(description.as_mut(), ctx, (480.0, 300.0)).unwrap();
        assert_eq!(
            description_rows(&description).last().map(String::as_str),
            Some("ending.")
        );
        ctx.provide_text_style(id, TextStyle::default()).unwrap();
        frames::idle(description.as_mut(), ctx, (480.0, 300.0)).unwrap();
        assert_eq!(description_rows(&description), pretty);
    });
}

#[test]
fn alert_dialog_description_fits_available_column_only_when_wrapped() {
    for short in [false, true] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::default();
            theme.motion.set(MotionPolicy::Instant);
            let state = AlertDialogState::new(true);
            let mut dialog: Box<AlertDialog> = AlertDialog::build(ctx).unwrap();
            let phase = State::new(String::new());
            let actions = StateCell::new(0);
            let recipe = theme.clone();
            let element_id = StateCell::new(None);
            let mounted_element = element_id.clone();
            dialog
                .configure::<fixture::Plain, _>(
                    ctx,
                    &theme,
                    &state,
                    AlertDialogProps::default(),
                    AlertDialogEvents::default(),
                    move |body, ctx, context| {
                        body.configure(ctx, context, &phase, &actions)?;
                        mounted_element.set(Some(body.description.id()));
                        if short {
                            body.description.configure_in(
                                ctx,
                                &recipe,
                                "Short confirmation.",
                                context,
                            )?;
                        }
                        Ok(())
                    },
                )
                .unwrap();
            let initial = frames::idle(dialog.as_mut(), ctx, (960.0, 720.0)).unwrap();
            let id = initial
                .unique_node_by_automation_id("description")
                .unwrap()
                .id;
            let element_id = element_id.get().get().unwrap();
            for (style, column) in [(Style::Nova, 352.0), (Style::Vega, 464.0)] {
                theme.style.set(style);
                let snapshot = frames::idle(dialog.as_mut(), ctx, (960.0, 720.0)).unwrap();
                let description = snapshot
                    .unique_node_by_automation_id("description")
                    .unwrap();
                assert_eq!(description.id, id);
                let (width, height) = ctx.tree.size(element_id).unwrap();
                if short {
                    assert!(width > 0.0 && width < column);
                    assert_eq!(height, 20.0);
                } else {
                    assert_eq!(width, column, "{style:?} grid column");
                    assert_eq!(height, if style == Style::Nova { 60.0 } else { 40.0 });
                }
            }
        });
    }
}

#[component(hierarchy:root { media { automatic } custom { authored } nested_media { wrapper { nested } } })]
struct MediaSizing {
    #[child]
    root: Rect,
    #[child]
    media: AlertDialogMedia,
    #[child]
    custom: AlertDialogMedia,
    #[child]
    nested_media: AlertDialogMedia,
    #[child]
    automatic: Svg,
    #[child]
    authored: Svg,
    #[child]
    wrapper: Rect,
    #[child]
    nested: Svg,
}

#[test]
fn alert_dialog_media_defaults_only_unsized_direct_svg_children() {
    with_build_context(|ctx| {
        const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path fill="currentColor" d="M1 1h14v14H1z"/></svg>"#;
        let theme = Theme::default();
        let mut root: Box<MediaSizing> = MediaSizing::build(ctx).unwrap();
        for media in [&mut root.media, &mut root.custom, &mut root.nested_media] {
            media
                .configure(ctx, &theme, AlertDialogPartProps::default())
                .unwrap();
        }
        root.automatic.data(SVG).unwrap();
        root.authored.data(SVG).unwrap();
        root.authored.width(px(18.0)).height(px(12.0));
        root.nested.data(SVG).unwrap();
        let automatic = root.automatic.id();
        let authored = root.authored.id();
        let nested = root.nested.id();
        for (style, size) in [
            (Style::Nova, 24.0),
            (Style::Vega, 32.0),
            (Style::Nova, 24.0),
        ] {
            theme.style.set(style);
            frames::idle(root.as_mut(), ctx, (960.0, 720.0)).unwrap();
            assert_eq!(ctx.tree.size(automatic).unwrap(), (size, size));
            assert_eq!(ctx.tree.size(authored).unwrap(), (18.0, 12.0));
            assert_eq!(ctx.tree.size(nested).unwrap(), (16.0, 16.0));
        }
    });
}
