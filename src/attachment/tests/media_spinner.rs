use super::*;
use crate::spinner::Spinner;
use gfx_ui::lib::taffy::Dimension;

#[component(hierarchy:root {attachment {media {direct} nested_media {wrapper {nested}}} outside})]
struct SpinnerScene {
    #[child]
    root: Rect,
    #[child]
    attachment: Attachment,
    #[child]
    media: AttachmentMedia,
    #[child]
    direct: Spinner,
    #[child]
    nested_media: AttachmentMedia,
    #[child]
    wrapper: Rect,
    #[child]
    nested: Spinner,
    #[child]
    outside: Spinner,
}

#[test]
fn only_direct_vertical_spinners_override_and_restore_live_authored_dimensions() {
    with_build_context(|ctx| {
        let mut scene = SpinnerScene::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let orientation = StateCell::new(AttachmentOrientation::Horizontal);
        let size = StateCell::new(AttachmentSize::Xs);
        scene.root.width(px(420.)).height(px(420.));
        scene
            .attachment
            .configure(
                ctx,
                &theme,
                AttachmentProps {
                    orientation_source: Some(&orientation),
                    size_source: Some(&size),
                    ..Default::default()
                },
            )
            .unwrap();
        for media in [&mut scene.media, &mut scene.nested_media] {
            media.configure(ctx, &theme, Default::default()).unwrap();
        }
        for spinner in [&mut scene.direct, &mut scene.nested, &mut scene.outside] {
            spinner.configure(ctx, &theme, Default::default()).unwrap();
        }
        let authored_width = StateCell::new(Dimension::length(18.));
        scene.direct.root.width(&authored_width).height(px(20.));
        scene.nested.root.width(px(18.)).height(px(20.));
        let identity = scene.direct.id();
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
        assert_eq!(scene.direct.root.get_base().get_size(), (18., 20.));

        orientation.set(AttachmentOrientation::Vertical);
        for variant in [
            AttachmentSize::Xs,
            AttachmentSize::Sm,
            AttachmentSize::Default,
        ] {
            size.set(variant);
            settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
            assert_eq!(scene.direct.root.get_base().get_size(), (24., 24.));
            assert_eq!(scene.nested.root.get_base().get_size(), (18., 20.));
            assert_eq!(scene.outside.root.get_base().get_size(), (16., 16.));
        }

        authored_width.set(Dimension::length(22.));
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
        assert_eq!(scene.direct.root.get_base().get_size(), (24., 24.));
        let attrs = State::new(data::Attributes::default().with("slot", "custom"));
        let alias = data::Provider::new(ctx, scene.direct.as_ref()).unwrap();
        alias.bind(ctx, &attrs).unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
        assert_eq!(scene.direct.root.get_base().get_size(), (22., 20.));
        attrs.set(data::Attributes::default());
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
        assert_eq!(scene.direct.root.get_base().get_size(), (24., 24.));
        orientation.set(AttachmentOrientation::Horizontal);
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 420.)).unwrap();
        assert_eq!(scene.direct.root.get_base().get_size(), (22., 20.));
        assert_eq!(scene.direct.id(), identity);
    });
}
