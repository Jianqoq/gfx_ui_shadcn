use gfx_ui_shadcn::{
    alert_dialog::*,
    gfx_ui::{
        build::Widget,
        elements::Text,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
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
