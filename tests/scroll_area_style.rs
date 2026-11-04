//! Caller declarations must control the actual rail/thumbnail, not merely an unused layout node.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        lib::taffy::{Dimension, LengthPercentage},
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::Theme,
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
fn caller_width_and_padding_define_actual_rail_and_thumb_geometry_reactively() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(300.)).height(px(180.));
        s.area.content_mut().width(px(600.)).height(px(900.));
        s.area
            .configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        let width = StateCell::new(Dimension::length(18.));
        let padding = StateCell::new(LengthPercentage::length(3.));
        s.area.inner.vertical.width(&width).pad(&padding);
        let root = s.area.inner.vertical.id();
        let thumb = s.area.inner.vertical.thumb().id();
        for (w, p) in [(18., 3.), (26., 5.)] {
            width.set(Dimension::length(w));
            padding.set(LengthPercentage::length(p));
            frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
            assert_eq!(s.area.inner.vertical.get_base().get_size(), (w, 180.));
            assert_eq!(
                s.area.inner.vertical.get_base().get_global_pos(),
                (300. - w, 0.)
            );
            assert_eq!(
                s.area.inner.vertical.thumb().get_base().get_size().0,
                w - 1. - p * 2.
            );
            assert_eq!(
                s.area.inner.vertical.thumb().get_base().get_global_pos().0,
                300. - w + 1. + p
            );
            assert_eq!(s.area.inner.vertical.id(), root);
            assert_eq!(s.area.inner.vertical.thumb().id(), thumb);
        }
    });
}

#[test]
fn custom_track_thickness_drives_the_other_axis_and_corner() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(300.)).height(px(180.));
        s.area.content_mut().width(px(600.)).height(px(900.));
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
        s.area.inner.vertical.width(px(18.));
        s.area.inner.horizontal.height(px(22.));
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(s.area.inner.vertical.get_base().get_size(), (18., 180.));
        assert_eq!(s.area.inner.horizontal.get_base().get_size(), (282., 22.));
        assert_eq!(
            s.area.inner.horizontal.get_base().get_global_pos(),
            (0., 158.)
        );
        assert_eq!(s.area.inner.corner.get_base().get_size(), (18., 22.));
        assert_eq!(
            s.area.inner.corner.get_base().get_global_pos(),
            (282., 158.)
        );
    });
}
#[test]
fn authored_thumb_margins_affect_the_ratio_and_scroll_position() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(500.)).height(px(400.));
        s.area.width(px(300.)).height(px(180.));
        s.area.content_mut().width(px(600.)).height(px(900.));
        s.area
            .configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        s.area.inner.vertical.pad(px(3.));
        s.area
            .inner
            .vertical
            .thumb_mut()
            .margin_top(px(2.))
            .margin_bottom(px(3.));
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        s.area.context().scroll_to(0., 360.).unwrap();
        frames::idle(s.as_mut(), ctx, (500., 400.)).unwrap();
        let thumb = s.area.inner.vertical.thumb();
        assert!((thumb.get_base().get_size().1 - 33.8).abs() < 0.001);
        assert!((thumb.get_base().get_global_pos().1 - 72.6).abs() < 0.001);
    });
}
