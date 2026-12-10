use gfx_ui_shadcn::{
    drawer::*,
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, SemanticRole},
        testing::{settled_semantic_snapshot, with_build_context},
        text::{TextStyle, TextWrapStyle},
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[component(hierarchy:root {title description})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    title: DrawerTitle,
    #[child]
    description: DrawerDescription,
}
fn body(
    content: &mut Box<DrawerContent<Body>>,
    ctx: &mut BuildContext,
    drawer: &DrawerContext,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let theme = drawer.theme()?;
    let body = content.children_mut();
    body.root.height(px(104.0)).flex_direction(flex_column());
    body.title
        .configure(ctx, &theme, "Replay settings", drawer)?;
    body.description
        .configure(ctx, &theme, "Choose a data source.", drawer)?;
    body.title.automation_id("title");
    body.description.automation_id("description");
    content.popup_mut().automation_id("drawer");
    content
        .swipe_handle()
        .root
        .automation_id("decorative handle");
    Ok(())
}
fn frame(drawer: &mut Drawer, ctx: &mut BuildContext, size: (f32, f32)) -> AutomationSnapshot {
    for _ in 0..4 {
        settled_semantic_snapshot(drawer, ctx, size).unwrap();
    }
    settled_semantic_snapshot(drawer, ctx, size).unwrap()
}

#[test]
fn drawer_description_balances_soft_lines_and_allows_an_authored_override() {
    let source = "No tasks to show right now. Add a task to get started.";
    let lines = |text: &Text| -> Vec<_> {
        text.with_prepared_layout(|layout| {
            layout
                .runs()
                .map(|run| {
                    let start = run.glyphs.iter().map(|glyph| glyph.start).min().unwrap();
                    let end = run.glyphs.iter().map(|glyph| glyph.end).max().unwrap();
                    run.text[start..end].trim().to_owned()
                })
                .collect()
        })
        .unwrap()
    };

    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(Mode::Light, style);
            let drawer: Box<Drawer> = Drawer::build(ctx).unwrap();
            let mut description = DrawerDescription::build(ctx).unwrap();
            let id = description.id();
            description
                .configure(ctx, &theme, source, &drawer.context())
                .unwrap();
            theme.provide_text_style(ctx, id).unwrap();
            description.root.width(px(260.));
            let size = (440., 200.);
            settled_semantic_snapshot(description.as_mut(), ctx, size).unwrap();

            // Measured on the pinned DrawerDescription in Chromium 158 with Inter 14/20.
            assert_eq!(
                lines(&description.root),
                ["No tasks to show right now.", "Add a task to get started."]
            );
            assert_eq!(description.root.get_buffer().lines[0].text(), source);
            assert_eq!(ctx.tree.size(id).unwrap(), (260., 40.));

            ctx.provide_text_style(
                id,
                TextStyle {
                    wrap_style: Some(TextWrapStyle::Auto),
                    ..Default::default()
                },
            )
            .unwrap();
            settled_semantic_snapshot(description.as_mut(), ctx, size).unwrap();
            assert_eq!(
                lines(&description.root),
                ["No tasks to show right now. Add a task", "to get started."]
            );

            ctx.provide_text_style(id, TextStyle::default()).unwrap();
            description.root.width(px(420.));
            settled_semantic_snapshot(description.as_mut(), ctx, size).unwrap();
            assert_eq!(lines(&description.root), [source]);
            assert_eq!(ctx.tree.size(id).unwrap(), (420., 20.));

            description.root.width(px(260.));
            settled_semantic_snapshot(description.as_mut(), ctx, size).unwrap();
            assert_eq!(
                lines(&description.root),
                ["No tasks to show right now.", "Add a task to get started."]
            );
            assert_eq!(description.id(), id);
        });
    }
}

#[test]
fn physical_popup_survives_direction_breakpoint_and_theme_changes() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut drawer = Drawer::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = DrawerState::new(true);
        let direction = StateCell::new(DrawerDirection::Left);
        drawer
            .configure(
                ctx,
                &theme,
                &state,
                DrawerProps {
                    direction_source: Some(&direction),
                    show_swipe_handle: true,
                    inset: 8.0,
                    ..Default::default()
                },
                DrawerEvents::default(),
                body,
            )
            .unwrap();
        let context = drawer.context();
        let snapshot = frame(&mut drawer, ctx, (600.0, 560.0));
        let id = context.popup_id().unwrap();
        assert_eq!(ctx.tree.size(id).unwrap(), (450.0, 544.0));
        let popup = snapshot.unique_node_by_automation_id("drawer").unwrap();
        let title = snapshot.unique_node_by_automation_id("title").unwrap();
        let description = snapshot
            .unique_node_by_automation_id("description")
            .unwrap();
        assert_eq!(popup.role, SemanticRole::Dialog);
        assert_eq!(popup.labelled_by, [title.id]);
        assert_eq!(popup.described_by, [description.id]);
        assert!(
            snapshot
                .unique_node_by_automation_id("decorative handle")
                .is_none()
        );
        frame(&mut drawer, ctx, (640.0, 560.0));
        assert_eq!(ctx.tree.size(id).unwrap(), (384.0, 544.0));
        direction.set(DrawerDirection::Up);
        theme.style.set(gfx_ui_shadcn::style::Style::Vega);
        frame(&mut drawer, ctx, (640.0, 560.0));
        assert_eq!(ctx.tree.size(id).unwrap(), (624.0, 117.0));
        assert_eq!(context.popup_id(), Some(id));
        let replacement = DrawerState::new(true);
        replacement.modal.set(DrawerModal::NonModal);
        drawer
            .configure(
                ctx,
                &theme,
                &replacement,
                DrawerProps {
                    direction_source: Some(&direction),
                    show_swipe_handle: true,
                    inset: 8.0,
                    ..Default::default()
                },
                DrawerEvents::default(),
                body,
            )
            .unwrap();
        state.open.set(false);
        frame(&mut drawer, ctx, (640.0, 560.0));
        assert_eq!(context.popup_id(), Some(id));
        context.close().unwrap();
        assert!(!replacement.open.get_val());
        let snapshot = frame(&mut drawer, ctx, (640.0, 560.0));
        assert!(snapshot.unique_node_by_automation_id("drawer").is_none());
        assert_eq!(context.status(), DrawerStatus::Closed);
    });
}

#[test]
fn snap_updates_own_source_and_preserve_veto_control_and_reentrant_publication() {
    with_build_context(|ctx| {
        let mut drawer = Drawer::build(ctx).unwrap();
        let theme = Theme::default();
        let state = DrawerState::default();
        let first = DrawerSnapPoint::Pixels(180.0);
        let second = DrawerSnapPoint::Fraction(0.65);
        let points = State::new(vec![first, second]);
        let veto = Rc::new(Cell::new(false));
        let changes = Rc::new(RefCell::new(Vec::new()));
        let context = drawer.context();
        let invoke = context.clone();
        let veto_in_callback = veto.clone();
        let recorded = changes.clone();
        drawer
            .configure(
                ctx,
                &theme,
                &state,
                DrawerProps {
                    snap_points_source: Some(&points),
                    ..Default::default()
                },
                DrawerEvents {
                    on_snap_point_change: Some(Rc::new(move |next, event| {
                        recorded.borrow_mut().push((next, event.reason));
                        if veto_in_callback.get() {
                            event.cancel();
                        } else if next == Some(second) {
                            invoke.set_snap_point(Some(first))?;
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
                body,
            )
            .unwrap();
        assert_eq!(context.snap_point().unwrap(), Some(first));
        assert!(!context.set_snap_point(Some(second)).unwrap());
        assert_eq!(context.snap_point().unwrap(), Some(first));
        assert_eq!(changes.borrow().len(), 2);
        veto.set(true);
        assert!(!context.set_snap_point(Some(second)).unwrap());
        assert_eq!(context.snap_point().unwrap(), Some(first));
        points.set(vec![second]);
        assert_eq!(context.snap_point().unwrap(), Some(second));

        let selected = StateCell::new(None);
        let replacement = State::new(vec![first, second]);
        drawer
            .configure(
                ctx,
                &theme,
                &state,
                DrawerProps {
                    snap_points_source: Some(&replacement),
                    snap_point: Some(&selected),
                    ..Default::default()
                },
                DrawerEvents::default(),
                body,
            )
            .unwrap();
        assert!(context.set_snap_point(Some(second)).unwrap());
        assert_eq!(context.snap_point().unwrap(), None);
        selected.set(Some(first));
        points.set(vec![]);
        assert_eq!(context.snap_point().unwrap(), Some(first));
        ctx.remove(drawer.id()).unwrap();
        assert!(context.snap_point().is_err());
    });
}

#[test]
fn invalid_inset_preserves_the_configured_native_drawer() {
    with_build_context(|ctx| {
        let mut drawer = Drawer::build(ctx).unwrap();
        let theme = Theme::default();
        let state = DrawerState::default();
        let points = [DrawerSnapPoint::Fraction(0.5)];
        drawer
            .configure(
                ctx,
                &theme,
                &state,
                DrawerProps {
                    snap_points: &points,
                    ..Default::default()
                },
                DrawerEvents::default(),
                body,
            )
            .unwrap();
        assert!(
            drawer
                .configure(
                    ctx,
                    &theme,
                    &state,
                    DrawerProps {
                        inset: f32::INFINITY,
                        ..Default::default()
                    },
                    DrawerEvents::default(),
                    body
                )
                .is_err()
        );
        assert_eq!(drawer.context().snap_point().unwrap(), Some(points[0]));
    });
}
