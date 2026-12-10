//! Extra exported ScrollBar parts participate through their actual area context and native hierarchy.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::Rect, layout::StyleExt, macros::component, prelude::*,
        testing::with_build_context,
    },
    scroll_area::{ScrollArea, ScrollBar, ScrollBarProps, ScrollOrientation},
    theme::Theme,
};
#[path = "support/frames.rs"]
mod frames;
#[component(hierarchy:root {horizontal})]
struct Scene {
    #[child]
    root: ScrollArea<Rect>,
    #[child]
    horizontal: ScrollBar,
}
#[test]
fn an_added_exported_bar_contributes_its_actual_thickness_to_the_shared_corner() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(300.)).height(px(180.));
        s.root.content_mut().width(px(600.)).height(px(900.));
        let theme = Theme::default();
        s.root.configure(ctx, &theme, Default::default()).unwrap();
        s.root.inner.vertical.width(px(18.));
        s.horizontal
            .configure(
                ctx,
                &theme,
                &s.root.context(),
                ScrollBarProps {
                    orientation: ScrollOrientation::Horizontal,
                    ..Default::default()
                },
            )
            .unwrap();
        s.horizontal.height(px(22.));
        frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
        assert_eq!(s.root.inner.viewport.get_base().get_size(), (300., 180.));
        assert_eq!(s.horizontal.get_base().get_size(), (282., 22.));
        assert_eq!(s.horizontal.get_base().get_global_pos(), (0., 158.));
        assert_eq!(s.root.inner.corner.get_base().get_size(), (18., 22.));
        assert!(s.root.inner.corner.is_visible());
    });
}

#[test]
fn exported_rail_and_thumb_obey_independent_authored_inline_directions() {
    use gfx_ui_shadcn::gfx_ui::{lib::taffy::Direction, props::BorderWidths, var::StateCell};

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let rail_direction = StateCell::new(Direction::Rtl);
        scene.root.width(px(240.)).height(px(160.));
        scene.root.inner.root.border_widths(BorderWidths::all(1.));
        scene.root.content_mut().width(px(360.)).height(px(520.));
        scene
            .root
            .configure(ctx, &theme, Default::default())
            .unwrap();
        let context = scene.root.context();
        scene
            .horizontal
            .configure(
                ctx,
                &theme,
                &context,
                ScrollBarProps {
                    orientation: ScrollOrientation::Horizontal,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.horizontal.layout_direction(&rail_direction);
        scene
            .horizontal
            .thumb_mut()
            .margin_left(px(5.))
            .margin_right(px(16.));

        let expect = |scene: &Scene, rail_left: f64, thumb_left: f64, thumb_width: f64| {
            let rail = scene.horizontal.get_base().world_bounds();
            let thumb = scene.horizontal.thumb().get_base().world_bounds();
            assert_eq!(rail.x0, rail_left);
            assert!((thumb.x0 - thumb_left).abs() < 0.025, "{thumb:?}");
            assert!((thumb.width() - thumb_width).abs() < 0.025, "{thumb:?}");
        };
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        context.scroll_to(61., 0.).unwrap();
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        expect(&scene, 11., 116.70729, 134.85936);

        rail_direction.set(Direction::Ltr);
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        expect(&scene, 1., 36.566666, 134.859375);
        context.scroll_to(62., 0.).unwrap();
        context.scroll_to(61., 0.).unwrap();
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        expect(&scene, 1., 40.294449, 149.40625);

        scene
            .horizontal
            .thumb_mut()
            .layout_direction(Direction::Rtl);
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        context.scroll_to(62., 0.).unwrap();
        context.scroll_to(61., 0.).unwrap();
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        expect(&scene, 1., 36.566666, 134.859375);

        let corner = scene.root.inner.corner.get_base().world_bounds();
        scene.root.inner.vertical.layout_direction(Direction::Rtl);
        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();
        assert_eq!(scene.root.inner.vertical.get_base().world_bounds().x0, 1.);
        assert_eq!(scene.root.inner.corner.get_base().world_bounds(), corner);
        expect(&scene, 1., 36.566666, 134.859375);
        assert_eq!(context.snapshot().unwrap().offset, (61., 0.));
    });
}

#[test]
fn fractional_rails_use_integer_dom_measurements_without_rounding_the_painted_boxes() {
    use gfx_ui_shadcn::gfx_ui::props::BorderWidths;

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        scene.root.width(px(240.25)).height(px(160.625));
        scene.root.inner.root.border_widths(BorderWidths::all(1.));
        scene
            .root
            .content_mut()
            .width(px(360.75))
            .height(px(520.25));
        scene
            .root
            .configure(ctx, &theme, Default::default())
            .unwrap();
        let context = scene.root.context();
        scene
            .horizontal
            .configure(
                ctx,
                &theme,
                &context,
                ScrollBarProps {
                    orientation: ScrollOrientation::Horizontal,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.horizontal.height(px(11.25));
        scene
            .root
            .inner
            .vertical
            .width(px(12.75))
            .height(px(111.375));

        frames::idle(scene.as_mut(), ctx, (250., 175.)).unwrap();

        assert_eq!(context.corner_size().unwrap(), (13., 11.));
        assert_eq!(scene.horizontal.get_base().get_size(), (225.25, 11.25));
        assert_eq!(
            scene.root.inner.vertical.get_base().get_size(),
            (12.75, 111.375)
        );
        assert!(
            (scene.horizontal.thumb().get_base().get_size().0 - 225. * 238. / 361.).abs() < 0.001
        );
        assert!(
            (scene.root.inner.vertical.thumb().get_base().get_size().1 - 100. * 159. / 520.).abs()
                < 0.001
        );
        assert_eq!(context.snapshot().unwrap().viewport, (238.25, 158.625));
        assert_eq!(context.snapshot().unwrap().content, (360.75, 520.25));

        context.scroll_to(61.125, 137.25).unwrap();
        assert_eq!(context.snapshot().unwrap().offset, (61.125, 137.25));
        frames::idle(scene.as_mut(), ctx, (250., 175.)).unwrap();
        assert!(
            (scene.root.inner.vertical.thumb().get_base().get_size().1 - 111. * 159. / 520.).abs()
                < 0.001
        );
    });
}

#[test]
fn rtl_containing_block_anchors_a_fixed_width_rail_at_inline_start() {
    use gfx_ui_shadcn::{direction::Direction, gfx_ui::props::BorderWidths};

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        scene.root.width(px(240.)).height(px(160.));
        scene.root.inner.root.border_widths(BorderWidths::all(1.));
        scene.root.content_mut().width(px(620.)).height(px(520.));
        scene
            .root
            .configure(
                ctx,
                &theme,
                gfx_ui_shadcn::scroll_area::ScrollAreaProps {
                    direction: Direction::Rtl,
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .horizontal
            .configure(
                ctx,
                &theme,
                &scene.root.context(),
                ScrollBarProps {
                    orientation: ScrollOrientation::Horizontal,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.horizontal.width(px(180.625));

        frames::idle(scene.as_mut(), ctx, (240., 160.)).unwrap();

        let track = scene.horizontal.get_base().world_bounds();
        assert_eq!(track.x0, 58.375);
        assert_eq!(track.x1, 239.);
    });
}

#[test]
fn scroll_area_hides_rails_when_subpixel_overflow_rounds_to_the_same_dom_extent() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(100.25)).height(px(100.25));
        area.content_mut().width(px(100.375)).height(px(100.375));
        area.configure(ctx, &Theme::default(), Default::default())
            .unwrap();
        frames::idle(area.as_mut(), ctx, (120., 120.)).unwrap();
        assert!(!area.inner.vertical.is_visible());
        assert!(!area.inner.corner.is_visible());
        assert!(!area.inner.viewport.interaction_handle().is_tab_stop());
        assert_eq!(area.context().overflow_state().unwrap(), Default::default());

        let context = area.context();
        assert_eq!(context.snapshot().unwrap().maximum(), (0.125, 0.125));
        context.scroll_to(0.0625, 0.0625).unwrap();
        assert_eq!(context.snapshot().unwrap().offset, (0.0625, 0.0625));
    });
}

#[component(hierarchy:root {slot})]
struct DynamicScene {
    #[child]
    root: ScrollArea<Rect>,
    #[child]
    slot: gfx_ui_shadcn::gfx_ui::elements::DynSlot,
}
#[test]
fn dynamic_unmount_remount_and_content_changes_release_and_reacquire_the_actual_refs() {
    with_build_context(|ctx| {
        let mut s = DynamicScene::build(ctx).unwrap();
        let theme = Theme::default();
        s.root.width(px(300.)).height(px(180.));
        s.root.content_mut().width(px(600.)).height(px(900.));
        s.root.configure(ctx, &theme, Default::default()).unwrap();
        s.root.inner.vertical.width(px(18.));
        s.slot
            .position(absolute())
            .width(pct(100.))
            .height(pct(100.))
            .inset_top(px(0.))
            .inset_left(px(0.));
        let slot = s.slot.handle();
        let scroll = s.root.context();
        for iteration in 0..2 {
            let (theme, area) = (theme.clone(), scroll.clone());
            slot.set_with::<ScrollBar, _>(move |bar, ctx| {
                bar.configure(
                    ctx,
                    &theme,
                    &area,
                    ScrollBarProps {
                        orientation: ScrollOrientation::Horizontal,
                        ..Default::default()
                    },
                )?;
                bar.height(px(22.));
                Ok(())
            })
            .unwrap();
            frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            if iteration != 0 {
                assert_eq!(scroll.corner_size().unwrap(), (18., 0.));
                scroll.scroll_by(0., 1.).unwrap();
                frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            }
            assert_eq!(s.root.inner.corner.get_base().get_size(), (18., 22.));
            scroll.scroll_to(20., 40.).unwrap();
            s.root.content_mut().width(px(120.)).height(px(80.));
            frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            assert_eq!(scroll.snapshot().unwrap().offset, (0., 0.));
            assert_eq!(scroll.corner_size().unwrap(), (0., 0.));
            assert!(!s.root.inner.corner.is_visible());

            s.root.content_mut().width(px(600.)).height(px(900.));
            frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            assert!(!s.root.inner.corner.is_visible());
            scroll.scroll_to(20., 40.).unwrap();
            frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            assert_eq!(s.root.inner.corner.get_base().get_size(), (18., 22.));
            slot.clear().unwrap();
            frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            assert_eq!(scroll.corner_size().unwrap(), (18., 22.));
            scroll.scroll_by(0., 1.).unwrap();
            frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
            assert_eq!(s.root.inner.corner.get_base().get_size(), (18., 0.));
        }
    });
}
#[test]
fn an_orientation_source_changes_the_registered_axis_before_the_next_corner_measurement() {
    use gfx_ui_shadcn::gfx_ui::var::StateCell;
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        s.root.width(px(300.)).height(px(180.));
        s.root.content_mut().width(px(600.)).height(px(900.));
        s.root.configure(ctx, &theme, Default::default()).unwrap();
        s.root.inner.vertical.width(px(18.));
        let axis = StateCell::new(ScrollOrientation::Horizontal);
        s.horizontal
            .configure(
                ctx,
                &theme,
                &s.root.context(),
                ScrollBarProps {
                    orientation_source: Some(&axis),
                    ..Default::default()
                },
            )
            .unwrap();
        s.horizontal.height(px(22.));
        frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
        assert_eq!(s.root.inner.corner.get_base().get_size(), (18., 22.));
        let scroll = s.root.context();
        axis.set(ScrollOrientation::Vertical);
        frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
        assert_eq!(scroll.corner_size().unwrap(), (18., 22.));
        scroll.scroll_by(0., 1.).unwrap();
        frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
        assert_eq!(s.root.inner.corner.get_base().get_size(), (10., 0.));
        axis.set(ScrollOrientation::Horizontal);
        frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
        assert_eq!(scroll.corner_size().unwrap(), (10., 0.));
        scroll.scroll_by(0., 1.).unwrap();
        frames::idle(s.as_mut(), ctx, (300., 180.)).unwrap();
        // Clearing the old vertical ref does not invent a fallback to the still-mounted default bar.
        assert_eq!(s.root.inner.corner.get_base().get_size(), (0., 22.));
    });
}

#[component(hierarchy:root {a b bar})]
struct RebindScene {
    #[child]
    root: Rect,
    #[child]
    a: ScrollArea<Rect>,
    #[child]
    b: ScrollArea<Rect>,
    #[child]
    bar: ScrollBar,
}
#[test]
fn rebinding_a_part_releases_only_its_previous_area_and_retirement_is_window_owned() {
    with_build_context(|ctx| {
        let mut s = RebindScene::build(ctx).unwrap();
        s.root.width(px(700.)).height(px(400.));
        let theme = Theme::default();
        for (area, x, thickness) in [(&mut s.a, 0., 18.), (&mut s.b, 320., 24.)] {
            area.position(absolute())
                .inset_left(px(x))
                .inset_top(px(0.))
                .width(px(300.))
                .height(px(180.));
            area.content_mut().width(px(600.)).height(px(900.));
            area.configure(ctx, &theme, Default::default()).unwrap();
            area.inner.vertical.width(px(thickness));
        }
        let (a, b) = (s.a.context(), s.b.context());
        for (area, to_a) in [(&a, true), (&b, false), (&a, true)] {
            s.bar
                .configure(
                    ctx,
                    &theme,
                    area,
                    ScrollBarProps {
                        orientation: ScrollOrientation::Horizontal,
                        ..Default::default()
                    },
                )
                .unwrap();
            s.bar.height(px(22.));
            frames::idle(s.as_mut(), ctx, (700., 400.)).unwrap();
            a.scroll_by(0., 1.).unwrap();
            b.scroll_by(0., 1.).unwrap();
            frames::idle(s.as_mut(), ctx, (700., 400.)).unwrap();
            assert_eq!(a.corner_size().unwrap(), (18., if to_a { 22. } else { 0. }));
            assert_eq!(b.corner_size().unwrap(), (24., if to_a { 0. } else { 22. }));
        }
        s.a.drop_widget(ctx).unwrap();
        assert!(a.corner_size().is_err());
        assert_eq!(b.corner_size().unwrap(), (24., 0.));
    });
}
