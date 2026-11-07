//! Browser-backed CardHeader inline containment through the public native parts.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    card::{
        Card, CardAction, CardContent, CardDescription, CardHeader, CardProps, CardSectionProps,
        CardTitle,
    },
    gfx_ui::{
        build::Widget, elements::Rect, layout::StyleExt, lib::taffy::Dimension, macros::component,
        prelude::*, testing::with_build_context,
    },
    style::Style,
    theme::{Mode, Theme},
};

#[component(hierarchy:card {
    header { title {headline} description {copy} action {control} }
    content {body}
})]
struct ContainmentScene {
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    headline: Rect,
    #[child]
    description: CardDescription,
    #[child]
    copy: Rect,
    #[child]
    action: CardAction,
    #[child]
    control: Rect,
    #[child]
    content: CardContent,
    #[child]
    body: Rect,
}

#[test]
fn card_header_contributes_only_its_empty_grid_inline_size() {
    for (style, expected) in [(Style::Nova, 36.0), (Style::Vega, 52.0)] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = ContainmentScene::build(ctx).unwrap();
            scene
                .card
                .configure(ctx, &theme, CardProps::default())
                .unwrap();
            scene
                .header
                .configure(ctx, &theme, CardSectionProps::default())
                .unwrap();
            scene.title.configure(ctx, &theme).unwrap();
            scene.description.configure(ctx, &theme).unwrap();
            scene.action.configure(ctx, &theme).unwrap();
            scene.content.configure(ctx, &theme).unwrap();
            scene.headline.width(px(160.0)).height(px(20.0));
            scene.copy.width(px(130.0)).height(px(20.0));
            scene.control.width(px(40.0)).height(px(28.0));
            scene.content.visible(false);
            scene.card.width(Dimension::max_content());

            frames::idle(scene.as_mut(), ctx, (600.0, 320.0)).unwrap();
            assert_eq!(
                ctx.tree.size(scene.card.id()).unwrap().0,
                expected,
                "{style:?} Card"
            );
            assert_eq!(ctx.tree.size(scene.header.id()).unwrap(), (expected, 44.0));
            assert_eq!(ctx.tree.size(scene.control.id()).unwrap(), (40.0, 28.0));

            scene.card.width(px(280.0));
            frames::idle(scene.as_mut(), ctx, (600.0, 320.0)).unwrap();
            assert_eq!(ctx.tree.size(scene.header.id()).unwrap(), (280.0, 44.0));

            scene.body.width(px(200.0)).height(px(25.0));
            scene.content.visible(true);
            scene.card.width(Dimension::max_content());
            frames::idle(scene.as_mut(), ctx, (600.0, 320.0)).unwrap();
            let width = if style == Style::Nova { 232.0 } else { 248.0 };
            assert_eq!(ctx.tree.size(scene.card.id()).unwrap().0, width);
            assert_eq!(ctx.tree.size(scene.header.id()).unwrap().0, width);
        });
    }
}
