use gfx_ui_shadcn::{
    button::ButtonEvents,
    gfx_ui::{
        build::Widget,
        elements::DynChildren,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    sheet::*,
    style::Style,
    theme::{FONT_INTER, Theme},
};

#[component(hierarchy:root {header {title description} fields footer})]
struct Body {
    #[child]
    root: DynChildren,
    #[child]
    header: SheetHeader,
    #[child]
    title: SheetTitle,
    #[child]
    description: SheetDescription,
    #[child]
    fields: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    footer: SheetFooter,
}
impl Body {
    fn configure(&mut self, ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext, theme: &Theme) {
        self.header.configure(theme);
        self.title.configure(theme, "Edit profile");
        self.description
            .configure(theme, "Make changes to your profile here.");
        self.fields.height(px(80.0)).flex_shrink(0.0);
        self.footer.configure();
        self.footer.root.height(px(64.0));
        self.header.automation_id("header");
        self.title.automation_id("title");
        self.description.automation_id("description");
        self.footer.automation_id("footer");
        let _ = ctx;
    }
}

#[test]
fn every_edge_uses_the_source_breakpoint_border_and_content_height_without_centered_dialog_chrome()
{
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let viewport = StateCell::new((960.0, 720.0));
        let side = StateCell::new(SheetSide::Right);
        let mut content: Box<SheetContent<Body>> = SheetContent::build(ctx).unwrap();
        content
            .configure(
                ctx,
                &theme,
                SheetContentProps {
                    side_source: Some(&side),
                    viewport: Some(&viewport),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        content.root.root.content.body.configure(ctx, &theme);
        let popup_id = content.popup_id();
        for style in [Style::Nova, Style::Vega] {
            theme.style.set(style);
            for width in [480.0, 639.0, 640.0, 960.0] {
                viewport.set((width, 720.0));
                for edge in [
                    SheetSide::Top,
                    SheetSide::Right,
                    SheetSide::Bottom,
                    SheetSide::Left,
                ] {
                    side.set(edge);
                    let snapshot = semantic_snapshot(&mut *content, ctx, (width, 720.0)).unwrap();
                    let popup = snapshot
                        .nodes
                        .iter()
                        .find(|n| n.role == SemanticRole::Dialog)
                        .unwrap()
                        .bounds;
                    let vertical = matches!(edge, SheetSide::Left | SheetSide::Right);
                    let expected_width = if vertical {
                        if width < 640.0 { width * 0.75 } else { 384.0 }
                    } else {
                        width
                    };
                    assert!(
                        (popup.width - expected_width).abs() < 0.02,
                        "{style:?}/{edge:?}/{width}: {popup:?}"
                    );
                    assert_eq!(
                        popup.x,
                        if edge == SheetSide::Right {
                            width - expected_width
                        } else {
                            0.0
                        }
                    );
                    if vertical {
                        assert_eq!(popup.height, 720.0);
                        assert_eq!(popup.y, 0.0);
                    } else {
                        assert!(popup.height < 300.0);
                        assert_eq!(
                            popup.y,
                            if edge == SheetSide::Bottom {
                                720.0 - popup.height
                            } else {
                                0.0
                            }
                        );
                    }
                    let title = snapshot.unique_node_by_automation_id("title").unwrap();
                    assert_eq!(title.heading_level, Some(2));
                    assert_eq!(
                        title.bounds.height,
                        if style == Style::Nova { 24.0 } else { 20.0 }
                    );
                    assert_eq!(
                        title.bounds.x,
                        popup.x + 16.0 + if edge == SheetSide::Right { 1.0 } else { 0.0 }
                    );
                    let footer = snapshot.unique_node_by_automation_id("footer").unwrap();
                    assert!(
                        (footer.bounds.y + footer.bounds.height
                            - (popup.y + popup.height
                                - if edge == SheetSide::Top { 1.0 } else { 0.0 }))
                        .abs()
                            < 0.02
                    );
                    assert_eq!(content.popup_id(), popup_id);
                }
            }
        }
    });
}

#[test]
fn sheet_motion_is_paint_only_and_close_visibility_and_viewport_sources_can_be_replaced() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let first = StateCell::new((480.0, 720.0));
        let second = StateCell::new((960.0, 720.0));
        let progress = StateCell::new(1.0);
        let mut content: Box<SheetContent> = SheetContent::build(ctx).unwrap();
        for source in [&first, &second] {
            content
                .configure(
                    ctx,
                    &theme,
                    SheetContentProps {
                        viewport: Some(source),
                        progress: Some(&progress),
                        show_close_button: false,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
        }
        first.set((300.0, 400.0));
        let id = content.popup_id();
        for value in [0.0, 0.5, 1.0] {
            progress.set(value);
            let snapshot = semantic_snapshot(&mut *content, ctx, (960.0, 720.0)).unwrap();
            assert_eq!(content.popup().get_size(), (384.0, 720.0));
            assert_eq!(content.popup_id(), id);
            assert!(
                snapshot
                    .nodes
                    .iter()
                    .all(|n| n.role != SemanticRole::Button)
            );
        }
    });
}

#[path = "support/frames.rs"]
mod frames;
#[test]
fn live_side_preserves_the_current_body_but_close_and_reopen_constructs_fresh_state() {
    use std::{cell::Cell, rc::Rc};
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let side = StateCell::new(SheetSide::Right);
        let state = SheetState::new(true);
        let count = Rc::new(Cell::new(0));
        let mounted = count.clone();
        let mut sheet: Box<Sheet> = Sheet::build(ctx).unwrap();
        sheet
            .configure::<gfx_ui_shadcn::gfx_ui::elements::Text, _>(
                ctx,
                &theme,
                &state,
                SheetProps {
                    side_source: Some(&side),
                    ..Default::default()
                },
                SheetEvents::default(),
                move |body, _, _| {
                    mounted.set(mounted.get() + 1);
                    body.text("Fresh".to_owned()).automation_id("body");
                    Ok(())
                },
            )
            .unwrap();
        let first = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        let id = first.unique_node_by_automation_id("body").unwrap().id;
        let popup = sheet.context().popup_id();
        for edge in [
            SheetSide::Left,
            SheetSide::Top,
            SheetSide::Bottom,
            SheetSide::Right,
        ] {
            side.set(edge);
            let next = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
            assert_eq!(next.unique_node_by_automation_id("body").unwrap().id, id);
            assert_eq!(sheet.context().popup_id(), popup);
            assert_eq!(count.get(), 1);
        }
        state.open.set(false);
        let closed = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        assert!(closed.unique_node_by_automation_id("body").is_none());
        assert_eq!(sheet.context().status(), SheetStatus::Closed);
        state.open.set(true);
        let reopened = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        assert_ne!(
            reopened.unique_node_by_automation_id("body").unwrap().id,
            id
        );
        assert_eq!(count.get(), 2);
        let context = sheet.context();
        ctx.remove(sheet.id()).unwrap();
        assert!(context.open(None).is_err());
    });
}
#[test]
fn controlled_and_canceled_sheet_proposals_do_not_construct_unowned_content() {
    use std::{cell::Cell, rc::Rc};
    with_build_context(|ctx| {
        for controlled in [false, true] {
            let state = if controlled {
                SheetState::controlled(StateCell::new(false))
            } else {
                SheetState::default()
            };
            let calls = Rc::new(Cell::new(0));
            let observed = calls.clone();
            let bodies = Rc::new(Cell::new(0));
            let mounted = bodies.clone();
            let mut sheet: Box<Sheet> = Sheet::build(ctx).unwrap();
            sheet
                .configure::<gfx_ui_shadcn::gfx_ui::elements::Text, _>(
                    ctx,
                    &Theme::default(),
                    &state,
                    SheetProps::default(),
                    SheetEvents::new(move |open, details| {
                        assert!(open);
                        observed.set(observed.get() + 1);
                        if !controlled {
                            details.cancel();
                        }
                        Ok(())
                    }),
                    move |_, _, _| {
                        mounted.set(mounted.get() + 1);
                        Ok(())
                    },
                )
                .unwrap();
            sheet.context().open(None).unwrap();
            frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
            assert_eq!(calls.get(), 1);
            assert_eq!(bodies.get(), 0);
            assert!(!state.open.get_val());
            assert_eq!(sheet.context().status(), SheetStatus::Closed);
        }
    });
}

#[test]
fn replacing_side_sources_retires_old_observers_and_replaces_only_the_next_mount_factory() {
    use gfx_ui_shadcn::gfx_ui::elements::Text;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = SheetState::new(true);
        let first = StateCell::new(SheetSide::Right);
        let second = StateCell::new(SheetSide::Top);
        let mut sheet: Box<Sheet> = Sheet::build(ctx).unwrap();
        for (source, label) in [(&first, "First"), (&second, "Second")] {
            sheet
                .configure::<Text, _>(
                    ctx,
                    &theme,
                    &state,
                    SheetProps {
                        side_source: Some(source),
                        ..Default::default()
                    },
                    SheetEvents::default(),
                    move |body, _, _| {
                        body.text(label.to_owned())
                            .accessible_name(label.to_owned())
                            .automation_id("body");
                        Ok(())
                    },
                )
                .unwrap();
            frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        }
        first.set(SheetSide::Left);
        let snapshot = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        let body = snapshot.unique_node_by_automation_id("body").unwrap();
        assert_eq!(body.name.as_deref(), Some("First"));
        let id = body.id;
        assert!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Dialog)
                .unwrap()
                .bounds
                .height
                < 720.0
        );
        second.set(SheetSide::Left);
        let snapshot = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        assert_eq!(
            snapshot.unique_node_by_automation_id("body").unwrap().id,
            id
        );
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Dialog)
                .unwrap()
                .bounds
                .height,
            720.0
        );
        state.open.set(false);
        frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        state.open.set(true);
        let snapshot = frames::idle(&mut *sheet, ctx, (960.0, 720.0)).unwrap();
        let body = snapshot.unique_node_by_automation_id("body").unwrap();
        assert_eq!(body.name.as_deref(), Some("Second"));
        assert_ne!(body.id, id);
    });
}
#[test]
fn a_foreign_title_configuration_is_rejected_before_mutating_the_existing_native_title() {
    with_build_context(|owner| {
        let sheet: Box<Sheet> = Sheet::build(owner).unwrap();
        let context = sheet.context();
        with_build_context(|foreign| {
            let mut title = SheetTitle::build(foreign).unwrap();
            let theme = Theme::default();
            title.configure(&theme, "Original");
            assert!(
                title
                    .configure_in(foreign, &theme, "Foreign", &context)
                    .is_err()
            );
            let snapshot = semantic_snapshot(&mut *title, foreign, (640.0, 100.0)).unwrap();
            assert_eq!(snapshot.nodes[0].name.as_deref(), Some("Original"));
        });
    });
}
