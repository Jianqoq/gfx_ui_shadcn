//! CSS scroll coordinates and nonvisual behavior direction are independent in the pinned source.
use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        build::Widget, elements::Rect, layout::StyleExt, prelude::*, testing::with_build_context,
        var::StateCell,
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::Theme,
};
#[path = "support/frames.rs"]
mod frames;

#[test]
fn css_inline_start_positions_fitting_and_overflowing_content_through_live_direction_changes() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        let direction = StateCell::new(Direction::Rtl);
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(120.)).height(px(80.));
        area.configure(
            ctx,
            &Theme::default(),
            ScrollAreaProps {
                direction_source: Some(&direction),
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        let original = area.content().id();
        for (dir, width, maximum, offset, left) in [
            (Direction::Rtl, 120., 0., 0., 80.),
            (Direction::Rtl, 360., 160., 0., -160.),
            (Direction::Rtl, 360., 160., 70., -90.),
            (Direction::Rtl, 120., 0., 70., 80.),
            (Direction::Ltr, 120., 0., 0., 0.),
            (Direction::Ltr, 360., 160., 70., -70.),
        ] {
            direction.set(dir);
            area.content_mut().width(px(width));
            frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
            assert_eq!(area.context().snapshot().unwrap().maximum().0, maximum);
            area.context().scroll_to(offset, 0.).unwrap();
            frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
            let origin = area.inner.viewport.get_base().get_global_pos().0;
            assert_eq!(area.content().get_base().get_global_pos().0 - origin, left);
            assert_eq!(area.content().id(), original);
        }
    });
}

#[test]
fn css_rtl_does_not_substitute_for_the_default_ltr_direction_context() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(300.));
        area.configure(
            ctx,
            &Theme::default(),
            ScrollAreaProps {
                direction: Direction::Rtl,
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        area.context().scroll_to(60., 0.).unwrap();
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let edges = area.context().overflow_state().unwrap();
        assert!(
            !edges.x_start,
            "negative CSS scrollLeft is clamped to zero by the independent LTR context"
        );
        assert!(edges.x_end);
    });
}
#[test]
fn a_live_provider_changes_viewport_behavior_without_moving_css_content_or_remounting_it() {
    with_build_context(|ctx| {
        let mut provider = DirectionProvider::<ScrollArea<Rect>>::build(ctx).unwrap();
        let direction = StateCell::new(Direction::Rtl);
        provider.configure(ctx, Some(&direction)).unwrap();
        let area = &mut provider.root;
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(300.));
        area.configure(
            ctx,
            &Theme::default(),
            ScrollAreaProps {
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        let id = area.content().id();
        frames::idle(provider.as_mut(), ctx, (200., 100.)).unwrap();
        provider.root.context().scroll_to(60., 0.).unwrap();
        frames::idle(provider.as_mut(), ctx, (200., 100.)).unwrap();
        let before = provider.root.content().get_base().get_global_pos();
        assert!(!provider.root.context().overflow_state().unwrap().x_start);
        direction.set(Direction::Ltr);
        frames::idle(provider.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(provider.root.context().overflow_state().unwrap().x_start);
        assert_eq!(provider.root.content().id(), id);
        assert_eq!(provider.root.content().get_base().get_global_pos(), before);
        assert_eq!(
            provider.root.context().snapshot().unwrap().offset,
            (60., 0.)
        );
    });
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {left {area} right})]
struct Reparented {
    #[child]
    root: Rect,
    #[child]
    left: DirectionProvider<Rect>,
    #[child]
    area: ScrollArea<Rect>,
    #[child]
    right: DirectionProvider<Rect>,
}
#[test]
fn reparenting_rebinds_the_viewport_and_configuration_replacement_keeps_its_new_provider() {
    with_build_context(|ctx| {
        let mut s = Reparented::build(ctx).unwrap();
        s.root.width(px(700.)).height(px(400.));
        s.left.width(px(300.)).height(px(180.));
        s.right.width(px(300.)).height(px(180.));
        let old = StateCell::new(Direction::Ltr);
        let current = StateCell::new(Direction::Rtl);
        s.left.configure(ctx, Some(&old)).unwrap();
        s.right.configure(ctx, Some(&current)).unwrap();
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(400.)).height(px(300.));
        let theme = Theme::default();
        s.area.configure(ctx, &theme, Default::default()).unwrap();
        frames::idle(s.as_mut(), ctx, (700., 400.)).unwrap();
        let c = s.area.context();
        let content = s.area.content().id();
        c.scroll_to(60., 0.).unwrap();
        assert!(c.overflow_state().unwrap().x_start);
        ctx.tree.set_children(s.left.id(), &[]).unwrap();
        ctx.tree.set_children(s.right.id(), &[s.area.id()]).unwrap();
        frames::idle(s.as_mut(), ctx, (700., 400.)).unwrap();
        assert!(!c.overflow_state().unwrap().x_start);
        old.set(Direction::Rtl);
        old.set(Direction::Ltr);
        assert!(!c.overflow_state().unwrap().x_start);
        current.set(Direction::Ltr);
        assert!(
            c.overflow_state().unwrap().x_start,
            "current provider updates before layout"
        );
        s.area.configure(ctx, &theme, Default::default()).unwrap();
        current.set(Direction::Rtl);
        frames::idle(s.as_mut(), ctx, (700., 400.)).unwrap();
        assert!(!c.overflow_state().unwrap().x_start);
        assert_eq!(s.area.content().id(), content);
        assert_eq!(c.snapshot().unwrap().offset, (60., 0.));
    });
}

#[test]
fn changing_css_direction_clamps_the_existing_raw_coordinate_without_resetting_vertical_scroll() {
    for initial in [Direction::Ltr, Direction::Rtl] {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            area.width(px(200.)).height(px(100.));
            area.content_mut().width(px(400.)).height(px(300.));
            let css = StateCell::new(initial);
            area.configure(
                ctx,
                &Theme::default(),
                ScrollAreaProps {
                    direction_source: Some(&css),
                    horizontal_scrollbar: true,
                    ..Default::default()
                },
            )
            .unwrap();
            frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
            area.context().scroll_to(60., 25.).unwrap();
            css.set(if initial == Direction::Rtl {
                Direction::Ltr
            } else {
                Direction::Rtl
            });
            frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
            assert_eq!(
                area.context().snapshot().unwrap().offset,
                (0., 25.),
                "a DOM CSS direction flip clamps the previous signed scrollLeft to its new bounds"
            );
        });
    }
}
