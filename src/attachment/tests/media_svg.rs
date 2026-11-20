use super::*;
use gfx_ui::interaction::PointerEvents;

#[component(hierarchy:root {attachment {
    direct {plain} nested {wrapper {wrapped}} custom {explicit}
} outside})]
struct MediaSvgScene {
    #[child]
    root: Rect,
    #[child]
    attachment: Attachment,
    #[child]
    direct: AttachmentMedia,
    #[child]
    plain: Svg,
    #[child]
    nested: AttachmentMedia,
    #[child]
    wrapper: Rect,
    #[child]
    wrapped: Svg,
    #[child]
    custom: AttachmentMedia,
    #[child]
    explicit: Svg,
    #[child]
    outside: Svg,
}

#[test]
fn media_styles_plain_and_wrapped_svgs_as_size_and_orientation_change() {
    with_build_context(|ctx| {
        let mut scene = MediaSvgScene::build(ctx).unwrap();
        let theme = Theme::default();
        let size = StateCell::new(AttachmentSize::Default);
        let orientation = StateCell::new(AttachmentOrientation::Horizontal);
        scene.root.width(px(420.)).height(px(420.));
        scene
            .attachment
            .configure(
                ctx,
                &theme,
                AttachmentProps {
                    size_source: Some(&size),
                    orientation_source: Some(&orientation),
                    ..Default::default()
                },
            )
            .unwrap();
        for media in [&mut scene.direct, &mut scene.nested, &mut scene.custom] {
            media.configure(ctx, &theme, Default::default()).unwrap();
        }
        scene.wrapper.align_items(align_start());
        for svg in [
            &mut scene.plain,
            &mut scene.wrapped,
            &mut scene.explicit,
            &mut scene.outside,
        ] {
            svg.data(ICON).unwrap();
        }
        scene.explicit.width(px(29.)).height(px(21.));
        scene.outside.width(px(19.)).height(px(20.));
        let ids = [scene.plain.id(), scene.wrapped.id(), scene.explicit.id()];
        for orientation_value in [
            AttachmentOrientation::Horizontal,
            AttachmentOrientation::Vertical,
        ] {
            orientation.set(orientation_value);
            for size_value in [
                AttachmentSize::Default,
                AttachmentSize::Sm,
                AttachmentSize::Xs,
            ] {
                size.set(size_value);
                settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
                let fallback = match (size_value, orientation_value) {
                    (AttachmentSize::Xs, _) => 14.,
                    (_, AttachmentOrientation::Vertical) => 24.,
                    _ => 16.,
                };
                for svg in [&scene.plain, &scene.wrapped] {
                    assert_eq!(svg.get_base().get_size(), (fallback, fallback));
                    assert_eq!(svg.pointer_events(), PointerEvents::None);
                }
                let custom_width = if size_value == AttachmentSize::Xs {
                    28.
                } else {
                    29.
                };
                assert_eq!(scene.explicit.get_base().get_size(), (custom_width, 21.));
                assert_eq!(scene.explicit.pointer_events(), PointerEvents::None);
                assert_eq!(scene.outside.get_base().get_size(), (19., 20.));
                assert_ne!(scene.outside.pointer_events(), PointerEvents::None);
                assert_eq!(
                    ids,
                    [scene.plain.id(), scene.wrapped.id(), scene.explicit.id()]
                );
            }
        }
    });
}
