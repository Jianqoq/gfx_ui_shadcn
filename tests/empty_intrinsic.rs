#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    empty::{EmptyMedia, EmptyMediaProps, EmptyMediaVariant},
    gfx_ui::{
        build::Widget,
        elements::{Rect, Svg},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    style::Style,
    theme::Theme,
};

const WIDE: &str = include_str!("fixtures/empty-intrinsic-wide.svg");
const TALL: &str = include_str!("fixtures/empty-intrinsic-tall.svg");

#[component(hierarchy:root {media {icon}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    media: EmptyMedia,
    #[child]
    icon: Svg,
}

#[test]
fn default_media_uses_document_intrinsics_and_restores_them_after_icon_variant() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::default();
            theme.style.set(style);
            let variant = StateCell::new(EmptyMediaVariant::Default);
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .width(px(320.))
                .height(px(200.))
                .flex_direction(flex_column())
                .align_items(align_start());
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
            scene.icon.data(WIDE).unwrap();
            let id = scene.icon.id();
            frames::idle(scene.as_mut(), ctx, (320., 200.)).unwrap();
            assert_eq!(ctx.tree.size(id).unwrap(), (24., 12.));
            assert_eq!(ctx.tree.size(scene.media.id()).unwrap(), (24., 12.));
            variant.set(EmptyMediaVariant::Icon);
            frames::idle(scene.as_mut(), ctx, (320., 200.)).unwrap();
            let icon_size = if style == Style::Nova { 16. } else { 24. };
            let media_size = if style == Style::Nova { 32. } else { 40. };
            assert_eq!(ctx.tree.size(id).unwrap(), (icon_size, icon_size));
            assert_eq!(
                ctx.tree.size(scene.media.id()).unwrap(),
                (media_size, media_size)
            );
            variant.set(EmptyMediaVariant::Default);
            frames::idle(scene.as_mut(), ctx, (320., 200.)).unwrap();
            assert_eq!(ctx.tree.size(id).unwrap(), (24., 12.));
            scene.icon.data(TALL).unwrap();
            frames::idle(scene.as_mut(), ctx, (320., 200.)).unwrap();
            assert_eq!(ctx.tree.size(id).unwrap(), (10.5, 21.));
            assert_eq!(ctx.tree.size(scene.media.id()).unwrap(), (10.5, 21.));
            assert_eq!(scene.icon.id(), id);
        });
    }
}
