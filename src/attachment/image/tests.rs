use super::*;
use crate::{
    attachment::{AttachmentMedia, AttachmentMediaProps, AttachmentMediaVariant},
    theme::Theme,
};
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};

#[component(hierarchy:media {image})]
struct Direct {
    #[child]
    media: AttachmentMedia,
    #[child]
    image: AttachmentImage,
}

#[component(hierarchy:media {wrapper {image}})]
struct Nested {
    #[child]
    media: AttachmentMedia,
    #[child]
    wrapper: Rect,
    #[child]
    image: AttachmentImage,
}

fn decoded() -> ImageBrush {
    ImageBrush::from_rgba8(120, 40, [23, 134, 71, 255].repeat(120 * 40)).unwrap()
}

#[test]
fn live_media_recipe_crops_direct_children_and_preserves_their_identity() {
    with_build_context(|ctx| {
        let mut fixture = Direct::build(ctx).unwrap();
        let variant = StateCell::new(AttachmentMediaVariant::Image);
        fixture
            .media
            .configure(
                ctx,
                &Theme::default(),
                AttachmentMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        fixture
            .image
            .configure(ctx, &decoded(), Some("Report thumbnail"))
            .unwrap();
        fixture.image.root.automation_id("ready-image");
        let identity = fixture.image.id();
        for kind in [
            AttachmentMediaVariant::Image,
            AttachmentMediaVariant::Icon,
            AttachmentMediaVariant::Image,
        ] {
            variant.set(kind);
            let snapshot = settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
            assert_eq!(fixture.image.id(), identity);
            assert_eq!(
                fixture
                    .image
                    .part
                    .as_ref()
                    .unwrap()
                    .facts()
                    .get_val()
                    .cover_image,
                kind == AttachmentMediaVariant::Image
            );
            let node = snapshot
                .unique_node_by_automation_id("ready-image")
                .unwrap();
            if kind == AttachmentMediaVariant::Image {
                assert!(
                    (node.bounds.width - node.bounds.height).abs() < 0.07,
                    "{:?}",
                    node.bounds
                );
            }
        }
        let invalid = ImageBrush::new("target/missing-attachment-image-unit-test.png");
        assert!(
            fixture
                .image
                .configure(ctx, &invalid, Some("Unaccepted"))
                .is_err()
        );
        let snapshot = settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
        let node = snapshot
            .unique_node_by_automation_id("ready-image")
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Report thumbnail"));
        fixture.image.configure(ctx, &decoded(), Some("")).unwrap();
        let snapshot = settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("ready-image")
                .is_none()
        );
    });
}

#[test]
fn media_does_not_apply_its_direct_image_rule_through_a_wrapper() {
    with_build_context(|ctx| {
        let mut fixture = Nested::build(ctx).unwrap();
        fixture
            .media
            .configure(
                ctx,
                &Theme::default(),
                AttachmentMediaProps {
                    variant: AttachmentMediaVariant::Image,
                    ..Default::default()
                },
            )
            .unwrap();
        fixture.wrapper.width(px(30.));
        fixture.image.configure(ctx, &decoded(), None).unwrap();
        settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
        assert!(
            !fixture
                .image
                .part
                .as_ref()
                .unwrap()
                .facts()
                .get_val()
                .cover_image
        );
    });
}

#[test]
fn pending_replacement_keeps_its_last_pixels_and_failure_keeps_the_image_box() {
    with_build_context(|ctx| {
        let mut fixture = Direct::build(ctx).unwrap();
        fixture
            .media
            .configure(
                ctx,
                &Theme::default(),
                AttachmentMediaProps {
                    variant: AttachmentMediaVariant::Image,
                    ..Default::default()
                },
            )
            .unwrap();
        let input = State::new(AttachmentImageSource::Loading);
        fixture
            .image
            .bind_source(ctx, &input, Some("Report thumbnail"))
            .unwrap();
        fixture.image.root.automation_id("image-lifecycle");
        let id = fixture.image.id();
        let mut frame = None;
        for (source, expected_size, fault) in [
            (AttachmentImageSource::Loading, None, false),
            (
                AttachmentImageSource::Ready(decoded()),
                Some((120, 40)),
                false,
            ),
            (AttachmentImageSource::Loading, Some((120, 40)), false),
            (AttachmentImageSource::Failed, None, true),
            (AttachmentImageSource::Loading, None, false),
            (
                AttachmentImageSource::Ready(ImageBrush::new("target/missing-lifecycle-image.png")),
                None,
                true,
            ),
            (
                AttachmentImageSource::Ready(decoded()),
                Some((120, 40)),
                false,
            ),
        ] {
            input.set(source);
            let current = settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
            let node = current
                .unique_node_by_automation_id("image-lifecycle")
                .unwrap();
            assert_eq!(node.name.as_deref(), Some("Report thumbnail"));
            assert_eq!(node.id, frame.get_or_insert((node.id, node.bounds)).0);
            assert_eq!(
                node.bounds,
                frame.unwrap().1,
                "layout moved during image loading"
            );
            assert_eq!(id, fixture.image.id());
            assert_eq!(fixture.image.decoded_size.get_val(), expected_size);
            assert_eq!(fixture.image.picture.is_visible(), expected_size.is_some());
            assert_eq!(fixture.image.fallback.is_visible(), fault);
        }
        fixture
            .image
            .bind_source(ctx, &State::new(AttachmentImageSource::Failed), Some(""))
            .unwrap();
        let current = settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
        assert!(
            current
                .unique_node_by_automation_id("image-lifecycle")
                .is_none()
        );
        assert!(fixture.image.fallback.is_visible());
    });
}

#[test]
fn replacing_or_dropping_the_owner_detaches_the_old_image_request() {
    with_build_context(|ctx| {
        let mut fixture = Direct::build(ctx).unwrap();
        fixture
            .media
            .configure(
                ctx,
                &Theme::default(),
                AttachmentMediaProps {
                    variant: AttachmentMediaVariant::Image,
                    ..Default::default()
                },
            )
            .unwrap();
        let old = State::new(AttachmentImageSource::Ready(decoded()));
        let next = State::new(AttachmentImageSource::Loading);
        fixture
            .image
            .bind_source(ctx, &old, Some("Original"))
            .unwrap();
        fixture
            .image
            .bind_source(ctx, &next, Some("Replacement"))
            .unwrap();
        old.set(AttachmentImageSource::Failed);
        settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
        assert_eq!(fixture.image.decoded_size.get_val(), Some((120, 40)));
        assert!(!fixture.image.fallback.is_visible());

        fixture
            .image
            .configure(ctx, &decoded(), Some("Static"))
            .unwrap();
        next.set(AttachmentImageSource::Failed);
        settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
        assert_eq!(fixture.image.decoded_size.get_val(), Some((120, 40)));
        assert!(!fixture.image.fallback.is_visible());
        assert!(fixture.image.input.borrow().is_none());

        fixture.image.bind_source(ctx, &next, None).unwrap();
        assert!(fixture.image.input.borrow().is_some());
        fixture.image.drop_widget(ctx).unwrap();
        assert!(fixture.image.input.borrow().is_none());
    });
}
