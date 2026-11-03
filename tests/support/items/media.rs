use gfx_ui_shadcn::{
    data::{Attributes, DataAttributes},
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        var::State,
    },
    item::*,
    theme::Theme,
};
#[component(hierarchy:root {media {image}})]
struct Picture {
    #[child]
    root: Item,
    #[child]
    media: ItemMedia,
    #[child]
    image: ItemImage,
}
#[test]
fn image_outside_the_image_variant_keeps_its_natural_dimensions() {
    with_build_context(|ctx| {
        let mut picture = Picture::build(ctx).unwrap();
        let theme = Theme::default();
        theme
            .motion
            .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
        picture
            .root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        picture.root.width(px(480.));
        picture
            .media
            .configure(ctx, &theme, ItemMediaProps::default())
            .unwrap();
        let image = gfx_ui_shadcn::gfx_ui::utils::brush::ImageBrush::from_rgba8(
            60,
            30,
            vec![255; 60 * 30 * 4],
        )
        .unwrap();
        picture.image.configure(ctx, &image, Some("Cover")).unwrap();
        picture.image.automation_id("image");
        let snapshot = semantic_snapshot(picture.as_mut(), ctx, (480., 300.)).unwrap();
        let image = snapshot.unique_node_by_automation_id("image").unwrap();
        assert_eq!((image.bounds.width, image.bounds.height), (60., 30.));
    });
}

#[component(hierarchy:root {media {icon}})]
struct IconRow {
    #[child]
    root: Item,
    #[child]
    media: DataAttributes<ItemMedia>,
    #[child]
    icon: ItemIcon,
}
#[test]
fn media_variant_classes_are_independent_of_overridden_data_attributes() {
    with_build_context(|ctx| {
        let mut row = IconRow::build(ctx).unwrap();
        let theme = Theme::default();
        row.root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        row.media
            .root
            .configure(
                ctx,
                &theme,
                ItemMediaProps {
                    variant: ItemMediaVariant::Icon,
                    ..Default::default()
                },
            )
            .unwrap();
        row.media
            .configure(
                ctx,
                &State::new(Attributes::default().with("variant", "image")),
            )
            .unwrap();
        row.icon.configure(ctx, r#"<svg width="24" height="24" xmlns="http://www.w3.org/2000/svg"><path d="M5 12h14"/></svg>"#, ItemIconProps::default()).unwrap();
        row.icon.automation_id("icon");
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        let icon = snapshot
            .unique_node_by_automation_id("icon")
            .unwrap()
            .bounds;
        assert_eq!((icon.width, icon.height), (16., 16.));
    });
}
#[test]
fn image_variant_changes_reuse_the_ready_image_and_restore_natural_size() {
    use gfx_ui_shadcn::gfx_ui::{utils::brush::ImageBrush, var::StateCell};
    with_build_context(|ctx| {
        let mut picture = Picture::build(ctx).unwrap();
        let theme = Theme::default();
        picture
            .root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        picture.root.width(px(480.));
        let source = StateCell::new(ItemMediaVariant::Image);
        picture
            .media
            .configure(
                ctx,
                &theme,
                ItemMediaProps {
                    variant_source: Some(&source),
                    ..Default::default()
                },
            )
            .unwrap();
        let image = ImageBrush::from_rgba8(60, 30, vec![255; 60 * 30 * 4]).unwrap();
        picture.image.configure(ctx, &image, Some("Cover")).unwrap();
        picture.image.automation_id("image");
        for (variant, expected) in [
            (ItemMediaVariant::Image, (40., 40.)),
            (ItemMediaVariant::Default, (60., 30.)),
            (ItemMediaVariant::Icon, (60., 30.)),
            (ItemMediaVariant::Image, (40., 40.)),
        ] {
            source.set(variant);
            let snapshot = semantic_snapshot(picture.as_mut(), ctx, (480., 300.)).unwrap();
            let node = snapshot.unique_node_by_automation_id("image").unwrap();
            assert_eq!((node.bounds.width, node.bounds.height), expected);
        }
        assert!(
            picture
                .image
                .configure(
                    ctx,
                    &ImageBrush::new("tests/fixtures/missing-item-image.png"),
                    Some("Wrong")
                )
                .is_err()
        );
        source.set(ItemMediaVariant::Default);
        let snapshot = semantic_snapshot(picture.as_mut(), ctx, (480., 300.)).unwrap();
        let node = snapshot.unique_node_by_automation_id("image").unwrap();
        assert_eq!((node.bounds.width, node.bounds.height), (60., 30.));
        assert_eq!(node.name.as_deref(), Some("Cover"));
    });
}
#[test]
fn invalid_icon_configuration_preserves_its_live_scoped_size_and_explicit_sizes_win() {
    use gfx_ui_shadcn::gfx_ui::var::StateCell;
    const SVG: &str = r#"<svg width="24" height="24" xmlns="http://www.w3.org/2000/svg"><path d="M5 12h14"/></svg>"#;
    with_build_context(|ctx| {
        let mut row = IconRow::build(ctx).unwrap();
        let theme = Theme::default();
        let variant = StateCell::new(ItemMediaVariant::Icon);
        row.root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        row.media
            .root
            .configure(
                ctx,
                &theme,
                ItemMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        row.icon
            .configure(ctx, SVG, ItemIconProps::default())
            .unwrap();
        row.icon.automation_id("icon");
        for (svg, size) in [
            ("invalid", Some(20.)),
            (SVG, Some(-1.)),
            (SVG, Some(f32::NAN)),
        ] {
            assert!(
                row.icon
                    .configure(ctx, svg, ItemIconProps { size })
                    .is_err()
            );
        }
        variant.set(ItemMediaVariant::Default);
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("icon")
                .unwrap()
                .bounds
                .width,
            24.
        );
        row.icon
            .configure(ctx, SVG, ItemIconProps { size: Some(20.) })
            .unwrap();
        variant.set(ItemMediaVariant::Icon);
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("icon")
                .unwrap()
                .bounds
                .width,
            20.
        );
    });
}
