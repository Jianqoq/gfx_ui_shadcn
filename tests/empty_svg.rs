#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    empty::{EmptyMedia, EmptyMediaProps, EmptyMediaVariant},
    gfx_ui::{
        self,
        build::Widget,
        elements::{Rect, Svg},
        interaction::PointerEvents,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    style::Style,
    theme::{Mode, Theme},
};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="currentColor" d="M4 4h16v16H4z"/></svg>"#;

#[component(hierarchy:media {wrapper {icon}})]
struct Scene {
    #[child]
    media: EmptyMedia,
    #[child]
    wrapper: Rect,
    #[child]
    icon: Svg,
}

#[test]
fn media_defaults_reach_nested_svg_and_track_style_and_variant() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let variant = StateCell::new(EmptyMediaVariant::Icon);
        let mut scene = Scene::build(ctx).unwrap();
        scene.wrapper.width(px(8.)).align_items(align_start());
        scene.icon.data(ICON).unwrap();
        scene
            .media
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        let id = scene.icon.id();
        for (style, kind, expected) in [
            (Style::Nova, EmptyMediaVariant::Icon, Some(16.)),
            (Style::Vega, EmptyMediaVariant::Icon, Some(24.)),
            (Style::Nova, EmptyMediaVariant::Default, None),
            (Style::Nova, EmptyMediaVariant::Icon, Some(16.)),
        ] {
            theme.style.set(style);
            variant.set(kind);
            frames::idle(scene.as_mut(), ctx, (200., 100.)).unwrap();
            assert_eq!(scene.icon.id(), id);
            if let Some(size) = expected {
                assert_eq!(scene.icon.get_base().get_size(), (size, size));
            } else {
                let projected = ctx.tree.taffy_style(id).unwrap();
                assert_eq!(projected.size.width, Dimension::auto());
                assert_eq!(projected.size.height, Dimension::auto());
            }
            assert_eq!(ctx.tree.taffy_style(id).unwrap().flex_shrink, 0.);
            assert_eq!(scene.icon.pointer_events(), PointerEvents::None);
        }
        assert_eq!(scene.wrapper.pointer_events(), PointerEvents::Inherit);
    });
}

#[test]
fn media_svg_defaults_keep_authored_axes_shrink_and_hit_overrides_live() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.wrapper.width(px(8.)).align_items(align_start());
        scene.icon.data(ICON).unwrap();
        let width = StateCell::new(Dimension::length(6.));
        let shrink = StateCell::new(1.);
        scene.icon.width(&width).flex_shrink(&shrink);
        scene.icon.set_pointer_events(PointerEvents::Auto);
        scene
            .media
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant: EmptyMediaVariant::Icon,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(scene.icon.get_base().get_size(), (6., 16.));
        assert_eq!(
            ctx.tree.taffy_style(scene.icon.id()).unwrap().flex_shrink,
            1.
        );
        assert_eq!(scene.icon.pointer_events(), PointerEvents::Auto);
        width.set(Dimension::length(0.));
        shrink.set(0.5);
        theme.style.set(Style::Vega);
        frames::idle(scene.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(scene.icon.get_base().get_size(), (0., 24.));
        assert_eq!(
            ctx.tree.taffy_style(scene.icon.id()).unwrap().flex_shrink,
            0.5
        );
        scene.icon.width(Dimension::auto());
        frames::idle(scene.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(
            ctx.tree.taffy_style(scene.icon.id()).unwrap().size.width,
            Dimension::length(24.)
        );
    });
}

#[test]
fn newly_inserted_svg_receives_defaults_and_reconfiguration_retires_old_sources() {
    with_build_context(|ctx| {
        let first = Theme::default();
        let second = Theme::new(Mode::Dark, Style::Vega);
        let variant = StateCell::new(EmptyMediaVariant::Icon);
        let mut media = EmptyMedia::build(ctx).unwrap();
        media
            .configure(
                ctx,
                &first,
                EmptyMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(media.as_mut(), ctx, (200., 100.)).unwrap();
        media
            .root
            .handle()
            .push_with::<Svg, _>(|svg, _| {
                svg.data(ICON)?;
                svg.automation_id("inserted");
                Ok(())
            })
            .unwrap();
        let snap = frames::idle(media.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(
            snap.unique_node_by_automation_id("inserted")
                .unwrap()
                .bounds
                .width,
            16.
        );
        media
            .configure(
                ctx,
                &second,
                EmptyMediaProps {
                    variant: EmptyMediaVariant::Icon,
                    ..Default::default()
                },
            )
            .unwrap();
        let snap = frames::idle(media.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(
            snap.unique_node_by_automation_id("inserted")
                .unwrap()
                .bounds
                .width,
            24.
        );
        let redraw = media.get_base().get_redraw_signal();
        redraw.set(false);
        first.style.set(Style::Vega);
        variant.set(EmptyMediaVariant::Default);
        assert!(
            !redraw.get(),
            "retired SVG defaults invalidated the live owner"
        );
    });
}

#[test]
fn rejected_dynamic_candidate_cannot_retire_a_live_media_configuration() {
    use gfx_ui::{elements::DynChildren, testing::semantic_snapshot};
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let theme = Theme::default();
        let foreign = Theme::new(Mode::Dark, Style::Vega);
        let media = Rc::new(RefCell::new(EmptyMedia::build(ctx).unwrap()));
        media
            .borrow_mut()
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant: EmptyMediaVariant::Icon,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(&mut **media.borrow_mut(), ctx, (200., 100.)).unwrap();
        let target = media.clone();
        let mut pending = DynChildren::build(ctx).unwrap();
        pending
            .handle()
            .push_with::<Rect, _>(move |_, ctx| {
                target
                    .borrow_mut()
                    .configure(ctx, &foreign, EmptyMediaProps::default())?;
                Err(anyhow::anyhow!("Reject candidate").into())
            })
            .unwrap();
        assert!(semantic_snapshot(pending.as_mut(), ctx, (200., 100.)).is_err());
        theme.style.set(Style::Vega);
        frames::idle(&mut **media.borrow_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(media.borrow().get_base().get_size(), (40., 40.));
    });
}
