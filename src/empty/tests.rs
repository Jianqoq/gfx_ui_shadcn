use super::*;
use crate::{
    data::{Attributes, DataAttributes, Reading},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_INTER, Mode},
};
use gfx_ui::{
    elements::{Rect, Text},
    layout::StyleExt,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::State,
};
use std::rc::Rc;

#[component(hierarchy:root {header title description content media})]
struct Slots {
    #[child]
    root: Empty,
    #[child]
    header: EmptyHeader,
    #[child]
    title: EmptyTitle,
    #[child]
    description: EmptyDescription,
    #[child]
    content: EmptyContent,
    #[child]
    media: DataAttributes<EmptyMedia>,
}

#[test]
fn all_empty_slots_and_media_variant_use_the_real_owner_and_alias_precedence() {
    with_build_context(|ctx| {
        let mut scene = Slots::build(ctx).unwrap();
        let theme = Theme::default();
        scene.root.configure(ctx, &theme).unwrap();
        scene.header.configure(ctx, &theme).unwrap();
        scene.title.configure(ctx, &theme).unwrap();
        scene.description.configure(ctx, &theme).unwrap();
        scene.content.configure(ctx, &theme).unwrap();
        let variant = StateCell::new(EmptyMediaVariant::Default);
        scene
            .media
            .root
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        let index = Reading::new(
            ctx,
            Rc::downgrade(&scene.root.get_base().get_redraw_signal()),
        );
        for (id, name) in [
            (scene.root.id(), "empty"),
            (scene.header.id(), "empty-header"),
            (scene.title.id(), "empty-title"),
            (scene.description.id(), "empty-description"),
            (scene.content.id(), "empty-content"),
            (scene.media.id(), "empty-icon"),
        ] {
            assert_eq!(index.value(ctx, id, "slot").as_deref(), Some(name));
        }
        let id = scene.media.id();
        assert_eq!(index.value(ctx, id, "variant").as_deref(), Some("default"));
        let attributes = State::new(Attributes::default().with("variant", "custom"));
        scene.media.configure(ctx, &attributes).unwrap();
        variant.set(EmptyMediaVariant::Icon);
        assert_eq!(index.value(ctx, id, "variant").as_deref(), Some("custom"));
        attributes.set(Attributes::default());
        assert_eq!(index.value(ctx, id, "variant").as_deref(), Some("icon"));
        scene
            .media
            .root
            .configure(ctx, &theme, EmptyMediaProps::default())
            .unwrap();
        variant.set(EmptyMediaVariant::Default);
        variant.set(EmptyMediaVariant::Icon);
        assert_eq!(scene.media.id(), id);
        assert_eq!(index.value(ctx, id, "variant").as_deref(), Some("default"));
    });
}

#[component(hierarchy:flow {media {first second} title {heading} description {copy} content {detail}})]
struct Composition {
    #[child]
    flow: LayoutDirectionProvider<Rect>,
    #[child]
    media: EmptyMedia,
    #[child]
    first: Rect,
    #[child]
    second: Rect,
    #[child]
    title: EmptyTitle,
    #[child]
    heading: Text,
    #[child]
    description: EmptyDescription,
    #[child]
    copy: Text,
    #[child]
    content: EmptyContent,
    #[child]
    detail: Text,
}

#[test]
fn empty_media_mirrors_authored_children_on_live_direction_change() {
    with_build_context(|ctx| {
        let mut scene = Composition::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Ltr);
        scene.flow.configure(ctx, &direction).unwrap();
        scene.flow.width(px(200.)).flex_direction(flex_column());
        scene
            .media
            .configure(ctx, &Theme::default(), EmptyMediaProps::default())
            .unwrap();
        scene.first.width(px(12.)).height(px(8.));
        scene.second.width(px(24.)).height(px(8.));
        let ids = (scene.first.id(), scene.second.id());
        for rtl in [false, true, false] {
            direction.set(if rtl {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            });
            settled_semantic_snapshot(scene.as_mut(), ctx, (200., 140.)).unwrap();
            let x = |id| ctx.tree.layout(id).unwrap().location.x;
            assert_eq!(x(scene.first.id()) > x(scene.second.id()), rtl);
            assert_eq!((scene.first.id(), scene.second.id()), ids);
        }
    });
}

#[test]
fn empty_default_text_line_heights_follow_the_authored_font_size() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let mut scene = Composition::build(ctx).unwrap();
            let theme = Theme::new(Mode::Light, style);
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            scene.flow.width(px(200.)).flex_direction(flex_column());
            scene.title.configure(ctx, &theme).unwrap();
            scene.description.configure(ctx, &theme).unwrap();
            scene.content.configure(ctx, &theme).unwrap();
            for text in [&mut scene.heading, &mut scene.copy, &mut scene.detail] {
                text.text("File".to_owned()).font_size(28.);
            }
            settled_semantic_snapshot(scene.as_mut(), ctx, (200., 160.)).unwrap();
            let height = |id| ctx.tree.layout(id).unwrap().size.height;
            let title = if style == Style::Nova {
                40.
            } else {
                28. * 28. / 18.
            };
            assert!((height(scene.heading.id()) - title).abs() < 0.01);
            assert_eq!(height(scene.copy.id()), 45.5);
            assert_eq!(height(scene.detail.id()), 40.);
        });
    }
}
