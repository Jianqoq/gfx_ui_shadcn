//! Native ready image with the direct-child AttachmentMedia image recipe.
use super::context::{Kind, Part};
use crate::image_cover::centered_cover;
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Dimension},
    macros::component,
    prelude::{absolute, pct, px},
    semantics::SemanticRole,
    utils::brush::ImageBrush,
    var::StateCell,
};

/// A decoded image that can be composed as a direct child of an AttachmentMedia.
/// Image variants use a square centered crop. Outside that scope, the native image
/// respects its natural size and aspect ratio.
#[component(hierarchy:root {picture},initialize:initialize,prepare:prepare)]
pub struct AttachmentImage {
    #[child]
    #[clip]
    pub root: Rect,
    #[child]
    #[view_transform]
    picture: Rect,
    #[default(None)]
    part: Option<Part>,
    #[default(StateCell::new((0., 0.)))]
    frame: StateCell<(f32, f32)>,
}

impl AttachmentImage {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Image)?);
        let id = self.id();
        let frame = self.frame.clone();
        self.root.on_layout_paint_update(ctx, move |event| {
            frame.set_if_changed(event.size(id)?);
            Ok(())
        });
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }

    /// Install a ready source. Image decoding and loading policy belong to the caller.
    /// A failed source validation leaves the current paint and accessible name intact.
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        image: &ImageBrush,
        alt: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        let natural @ (iw, ih) = image.dimensions()?;
        let b = &part.bindings;
        b.clear();
        let facts = part.facts();
        let size = facts.clone();
        self.root
            .width(&b.cell([size.dependency()], move || {
                if size.get_val().cover_image {
                    Dimension::percent(1.)
                } else {
                    Dimension::length(iw as f32)
                }
            }))
            .height(Dimension::auto())
            .max_width(pct(100.))
            .aspect_ratio(&b.cell([facts.dependency()], {
                let facts = facts.clone();
                move || {
                    Some(if facts.get_val().cover_image {
                        1.
                    } else {
                        iw as f32 / ih as f32
                    })
                }
            }));
        let semantics = self.root.semantics_handle();
        semantics.set_role(SemanticRole::Image);
        semantics.set_excluded(alt == Some(""));
        if let Some(alt) = alt {
            semantics.set_name(alt);
        } else {
            semantics.clear_name();
        }
        self.picture
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(iw as f32))
            .height(px(ih as f32))
            .color(Brush::Image(image.clone()))
            .exclude_from_semantics();
        let frame = self.frame.clone();
        self.picture
            .translate(&b.cell([frame.dependency(), facts.dependency()], move || {
                let size = frame.get_val();
                if facts.get_val().cover_image {
                    centered_cover(natural, size)
                } else {
                    Affine::scale_non_uniform(
                        f64::from(size.0) / f64::from(iw),
                        f64::from(size.1) / f64::from(ih),
                    )
                }
            }));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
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
                let snapshot =
                    settled_semantic_snapshot(fixture.as_mut(), ctx, (200., 120.)).unwrap();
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
}
