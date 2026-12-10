//! Actual typed scroll content, configuration replacement, ownership and viewport geometry.
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    style::Style,
    theme::{Mode, Theme},
};
#[path = "support/frames.rs"]
mod frames;
#[component(hierarchy:root {area})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    area: ScrollArea<Rect>,
}
#[test]
fn configuration_replacement_retires_old_direction_and_bar_sources() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(400.)).height(px(500.));
        let theme = Theme::new(Mode::Light, Style::Nova);
        let old = StateCell::new(Direction::Rtl);
        let bars = StateCell::new(true);
        s.area
            .configure(
                ctx,
                &theme,
                ScrollAreaProps {
                    direction_source: Some(&old),
                    horizontal_scrollbar_source: Some(&bars),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        s.area
            .configure(ctx, &theme, ScrollAreaProps::default())
            .unwrap();
        old.set(Direction::Ltr);
        old.set(Direction::Rtl);
        bars.set(false);
        bars.set(true);
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(
            s.area.context().snapshot().unwrap().direction,
            Direction::Ltr
        );
        assert!(!s.area.inner.horizontal.is_visible());
    });
}
#[test]
fn scrolling_retains_content_and_clips_hit_testing_to_the_viewport() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(400.)).height(px(500.));
        s.area
            .configure(
                ctx,
                &Theme::new(Mode::Light, Style::Nova),
                ScrollAreaProps {
                    horizontal_scrollbar: true,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        let id = s.area.content().id();
        let topology = ctx.tree.structure_generation();
        let c = s.area.context();
        assert_eq!(c.snapshot().unwrap().viewport, (200., 100.));
        assert_eq!(c.snapshot().unwrap().content, (400., 500.));
        c.scroll_to(75.25, 140.5).unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(s.area.content().id(), id);
        assert_eq!(ctx.tree.structure_generation(), topology);
        assert_eq!(
            s.area.content().get_base().get_global_pos(),
            (-75.25, -140.5)
        );
        let mut hits = gfx_ui_shadcn::gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(!s.area.hit_test(&mut hits, (250., 110.), None).unwrap());
        s.area.content_mut().width(px(100.)).height(px(50.));
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(c.snapshot().unwrap().offset, (0., 0.));
        assert!(!s.area.inner.vertical.is_visible());
        assert!(!s.area.inner.horizontal.is_visible());
        settled_semantic_snapshot(s.as_mut(), ctx, (500., 400.)).unwrap();
    });
}

#[test]
fn viewport_without_overflow_accepts_explicit_focus_but_stays_out_of_tab_order() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(100.)).height(px(50.));
        s.area
            .configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert!(!s.area.inner.viewport.interaction_handle().is_tab_stop());
        s.area.inner.viewport.automation_id("viewport");
        let snapshot = frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.automation_id.as_deref() == Some("viewport"))
                .unwrap()
                .focusable
        );
    });
}

#[test]
fn content_only_resize_updates_scroll_range_before_rails_and_tab_stop() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let window = (500., 400.);
        scene.root.width(px(window.0)).height(px(window.1));
        scene.area.width(px(200.)).height(px(100.));
        scene.area.content_mut().width(px(100.)).height(px(50.));
        scene
            .area
            .configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();

        let scroll = scene.area.context();
        let viewport = scene.area.inner.viewport.interaction_handle();
        frames::idle(scene.as_mut(), ctx, window).unwrap();
        assert!(!scene.area.inner.vertical.is_visible());
        assert!(!viewport.is_tab_stop());

        // Base UI observes the viewport box. Changing only its contents does not
        // refresh the rails until the box changes or the viewport emits scroll.
        scene.area.content_mut().height(px(300.));
        frames::idle(scene.as_mut(), ctx, window).unwrap();
        assert_eq!(scroll.snapshot().unwrap().maximum(), (0., 200.));
        assert!(!scene.area.inner.vertical.is_visible());
        assert!(!viewport.is_tab_stop());
        assert!(!scroll.overflow_state().unwrap().y_end);

        assert!(scroll.scroll_to(0., 80.).unwrap());
        frames::idle(scene.as_mut(), ctx, window).unwrap();
        assert!(scene.area.inner.vertical.is_visible());
        assert!(viewport.is_tab_stop());
        assert!(scroll.overflow_state().unwrap().y_end);

        scroll.scroll_to(0., 0.).unwrap();
        scene.area.content_mut().height(px(50.));
        frames::idle(scene.as_mut(), ctx, window).unwrap();
        assert_eq!(scroll.snapshot().unwrap().maximum(), (0., 0.));
        assert!(scene.area.inner.vertical.is_visible());
        assert!(viewport.is_tab_stop());

        scene.area.height(px(120.));
        frames::idle(scene.as_mut(), ctx, window).unwrap();
        assert!(!scene.area.inner.vertical.is_visible());
        assert!(!viewport.is_tab_stop());
        assert!(!scroll.overflow_state().unwrap().y_end);
    });
}

#[test]
fn source_vertical_full_height_overlays_content_even_with_a_corner() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(400.)).height(px(500.));
        s.area
            .configure(
                ctx,
                &Theme::default(),
                ScrollAreaProps {
                    horizontal_scrollbar: true,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(s.area.inner.viewport.get_base().get_size(), (200., 100.));
        // Official h-full wins over the vertical rail's bottom inset; the horizontal rail reserves the corner.
        assert_eq!(s.area.inner.vertical.get_base().get_size(), (10., 100.));
        assert_eq!(s.area.inner.horizontal.get_base().get_size(), (190., 10.));
    });
}

#[test]
fn live_resizing_keeps_position_until_the_new_range_requires_clamping() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension;
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        let width = StateCell::new(Dimension::length(200.));
        let height = StateCell::new(Dimension::length(100.));
        s.area.width(&width).height(&height);
        s.area.content_mut().width(px(400.)).height(px(500.));
        s.area
            .configure(
                ctx,
                &Theme::default(),
                ScrollAreaProps {
                    horizontal_scrollbar: true,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        let c = s.area.context();
        let id = s.area.content().id();
        c.scroll_to(100., 250.).unwrap();
        width.set(Dimension::length(350.));
        height.set(Dimension::length(300.));
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(c.snapshot().unwrap().offset, (50., 200.));
        assert_eq!(s.area.content().id(), id);
        s.area.visible(false);
        let snapshot = frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert!(snapshot.nodes.iter().all(|n| !n.visible));
    });
}
#[test]
fn overflow_flags_follow_both_boundaries_threshold_changes_and_source_replacement() {
    use gfx_ui_shadcn::scroll_area::OverflowEdges;
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(400.)).height(px(500.));
        let threshold = StateCell::new(OverflowEdges::uniform(25.));
        s.area
            .configure(
                ctx,
                &Theme::default(),
                ScrollAreaProps {
                    overflow_edge_threshold_source: Some(&threshold),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        let c = s.area.context();
        c.scroll_to(20., 380.).unwrap();
        let edges = c.overflow_state().unwrap();
        assert!(!edges.x_start && edges.x_end && edges.y_start && !edges.y_end);
        threshold.set(OverflowEdges::uniform(0.));
        let edges = c.overflow_state().unwrap();
        assert!(edges.x_start && edges.y_end);
        c.scroll_to(0.75, 399.5).unwrap();
        let edges = c.overflow_state().unwrap();
        assert!(!edges.x_start && !edges.y_end);
        s.area
            .configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        threshold.set(OverflowEdges::uniform(999.));
        assert!(c.overflow_state().unwrap().x_end);
    });
}
#[test]
fn retired_controllers_and_cross_window_configuration_cannot_mutate_a_live_area() {
    let context = with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        area.context()
    });
    assert!(context.snapshot().is_err());
    assert!(context.scroll_to(1., 2.).is_err());
    with_build_context(|first| {
        let mut area = ScrollArea::<Rect>::build(first).unwrap();
        area.configure(first, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        let c = area.context();
        with_build_context(|other| {
            let mut bar = gfx_ui_shadcn::scroll_area::ScrollBar::build(other).unwrap();
            assert!(
                bar.configure(other, &Theme::default(), &c, Default::default())
                    .is_err()
            );
        });
        assert_eq!(area.context().snapshot().unwrap().offset, (0., 0.));
    });
}

#[test]
fn stable_scene_preserves_rail_and_thumb_geometry_without_paint_invalidation() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(200.)).height(px(100.));
        s.area.content_mut().width(px(400.)).height(px(500.));
        s.area
            .configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        // Simulate consumption by the preceding paint, then observe another unchanged scene traversal.
        s.area
            .inner
            .vertical
            .get_base_mut()
            .remove_common_dirty(Rect::SIZE_DIRTY);
        s.area
            .inner
            .vertical
            .thumb_mut()
            .get_base_mut()
            .remove_common_dirty(Rect::SIZE_DIRTY);
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert!(
            !s.area
                .inner
                .vertical
                .get_base()
                .is_common_dirty(Rect::SIZE_DIRTY)
        );
        assert!(
            !s.area
                .inner
                .vertical
                .thumb()
                .get_base()
                .is_common_dirty(Rect::SIZE_DIRTY)
        );
    });
}
