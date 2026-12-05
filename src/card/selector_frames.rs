//! Assert geometry in the first settled frame, without waiting for another native frame.
use super::*;
use crate::{
    data::{Attributes, DataAttributes},
    style::Style,
    theme::Mode,
};
use gfx_ui::{
    build::Widget,
    elements::{Rect, Text},
    hit_test::result::BoxHitTestResult,
    layout::StyleExt,
    lib::taffy::LengthPercentage,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::State,
};

#[test]
fn committed_footer_slot_updates_card_padding_in_its_first_frame() {
    with_build_context(|ctx| {
        let mut card = Card::build(ctx).unwrap();
        card.configure(ctx, &Theme::default(), CardProps::default())
            .unwrap();
        card.width(px(240.0));
        let id = card.id();
        let frame = |card: &mut Card, ctx: &mut BuildContext| {
            settled_semantic_snapshot(card, ctx, (240.0, 320.0)).unwrap();
            ctx.tree.node(id).unwrap().style().padding.bottom
        };
        assert_eq!(frame(&mut card, ctx), LengthPercentage::length(16.0));
        let children = card.root.handle();
        let (footer, _) = children
            .push_with::<DataAttributes<Rect>, _>(|node, ctx| {
                node.configure(
                    ctx,
                    &State::new(Attributes::default().with("slot", "card-footer")),
                )?;
                node.visible(false);
                Ok(())
            })
            .unwrap();

        let padding = frame(&mut card, ctx);
        assert_eq!(ctx.tree.node(id).unwrap().child_ids().count(), 1);
        assert_eq!(padding, LengthPercentage::length(0.0));

        children.remove(footer).unwrap();
        let padding = frame(&mut card, ctx);
        assert_eq!(ctx.tree.node(id).unwrap().child_ids().count(), 0);
        assert_eq!(padding, LengthPercentage::length(16.0));
    });
}

#[test]
fn committed_leading_image_and_card_use_the_same_first_frame() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut card = Card::build(ctx).unwrap();
            card.configure(ctx, &theme, CardProps::default()).unwrap();
            card.width(px(240.0));
            let normal_padding = style.card_spacing(false);
            let id = card.id();
            let frame = |card: &mut Card, ctx: &mut BuildContext| {
                settled_semantic_snapshot(card, ctx, (240.0, 320.0)).unwrap()
            };
            frame(&mut card, ctx);
            assert_eq!(
                ctx.tree.node(id).unwrap().style().padding.top,
                LengthPercentage::length(normal_padding)
            );

            let children = card.root.handle();
            let (image, _) = children
                .push_with::<CardImage, _>(move |image, ctx| {
                    image.configure(ctx, &theme)?;
                    image
                        .automation_id("image")
                        .width(px(100.0))
                        .height(px(32.0))
                        .margin_left(px(24.0));
                    Ok(())
                })
                .unwrap();
            let snapshot = frame(&mut card, ctx);
            assert_eq!(
                ctx.tree.node(id).unwrap().style().padding.top,
                LengthPercentage::length(0.0)
            );
            let image_node = snapshot.unique_node_by_automation_id("image").unwrap();
            assert_eq!(image_node.bounds.x, 24.0);
            assert_eq!(image_node.bounds.y, 0.0);
            assert_eq!(image_node.bounds.height, 32.0);
            let image_root = ctx.tree.node(id).unwrap().child_ids().next().unwrap();
            // The inset makes this corner depend on the image radius rather than the Card clip.
            for (point, expected) in [((24.5, 0.5), false), ((48.0, 16.0), true)] {
                let mut hits = BoxHitTestResult::default();
                card.hit_test(&mut hits, point, None).unwrap();
                assert_eq!(
                    hits.entries()
                        .iter()
                        .any(|entry| entry.target == image_root),
                    expected
                );
            }

            children.remove(image).unwrap();
            let snapshot = frame(&mut card, ctx);
            assert!(snapshot.unique_node_by_automation_id("image").is_none());
            assert_eq!(
                ctx.tree.node(id).unwrap().style().padding.top,
                LengthPercentage::length(normal_padding)
            );
        });
    }
}

#[component(hierarchy:root,prepare:prepare)]
struct LateAttributes {
    #[child]
    root: Rect,
    #[default(Vec::new())]
    pending: Vec<(State<Attributes>, Attributes)>,
}
impl LateAttributes {
    fn prepare(&mut self, _: &BuildContext) -> anyhow::Result<()> {
        for (source, value) in self.pending.drain(..) {
            source.set(value);
        }
        Ok(())
    }
}

#[component(hierarchy:card {
    header { title { label } action description }
    late tail footer
})]
struct CardWithLateSelectors {
    #[child]
    card: DataAttributes<Card>,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    label: Text,
    #[child]
    action: DataAttributes<Rect>,
    #[child]
    description: DataAttributes<Rect>,
    #[child]
    late: LateAttributes,
    #[child]
    tail: CardContent,
    #[child]
    footer: DataAttributes<Rect>,
}

#[test]
fn late_card_attributes_settle_already_prepared_grid_padding_and_title() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = CardWithLateSelectors::build(ctx).unwrap();
            let default = style.card_spacing(false);
            let small = style.card_spacing(true);
            let card_size = State::new(Attributes::default().without("size"));
            let action_slot = State::new(Attributes::default());
            let description_slot = State::new(Attributes::default());
            let footer_slot = State::new(Attributes::default());
            scene
                .card
                .root
                .configure(
                    ctx,
                    &theme,
                    CardProps {
                        size: CardSize::Sm,
                        ..Default::default()
                    },
                )
                .unwrap();
            scene.card.configure(ctx, &card_size).unwrap();
            scene.card.width(px(240.0));
            scene
                .header
                .configure(ctx, &theme, CardSectionProps::default())
                .unwrap();
            scene.title.configure(ctx, &theme).unwrap();
            scene
                .label
                .text("Run details".to_owned())
                .automation_id("label");
            scene.action.configure(ctx, &action_slot).unwrap();
            scene.description.configure(ctx, &description_slot).unwrap();
            scene.footer.configure(ctx, &footer_slot).unwrap();
            scene.action.visible(false);
            scene.description.visible(false);
            scene.footer.visible(false);
            scene
                .late
                .position(absolute())
                .width(px(0.0))
                .height(px(0.0));
            // CardContent prepares after LateAttributes and refreshes the shared index.
            scene.tail.configure(ctx, &theme).unwrap();

            let card = scene.card.id();
            let header = scene.header.id();
            let frame = |scene: &mut CardWithLateSelectors, ctx: &mut BuildContext| {
                let snap = settled_semantic_snapshot(scene, ctx, (240.0, 320.0)).unwrap();
                let card = ctx.tree.node(card).unwrap();
                let header = ctx.tree.node(header).unwrap();
                (
                    card.style().padding.top,
                    card.style().padding.bottom,
                    header.style().grid_template_columns.len(),
                    header.style().grid_template_rows.len(),
                    snap.unique_node_by_automation_id("label").unwrap().clone(),
                )
            };
            let initial = frame(&mut scene, ctx);
            assert_eq!(
                (initial.0, initial.1, initial.2, initial.3),
                (
                    LengthPercentage::length(default),
                    LengthPercentage::length(default),
                    0,
                    0
                )
            );
            scene.late.pending = vec![
                (card_size.clone(), Attributes::default()),
                (
                    action_slot.clone(),
                    Attributes::default().with("slot", "card-action"),
                ),
                (
                    description_slot.clone(),
                    Attributes::default().with("slot", "card-description"),
                ),
                (
                    footer_slot.clone(),
                    Attributes::default().with("slot", "card-footer"),
                ),
            ];
            let changed = frame(&mut scene, ctx);
            assert_eq!(
                (changed.0, changed.1, changed.2, changed.3),
                (
                    LengthPercentage::length(small),
                    LengthPercentage::length(if style == Style::Nova { 0.0 } else { small }),
                    2,
                    2
                )
            );
            assert_eq!(changed.4.id, initial.4.id);
            assert!(changed.4.bounds.height < initial.4.bounds.height);

            scene.late.pending = vec![
                (card_size, Attributes::default().without("size")),
                (action_slot, Attributes::default()),
                (description_slot, Attributes::default()),
                (footer_slot, Attributes::default()),
            ];
            let restored = frame(&mut scene, ctx);
            assert_eq!(
                (restored.0, restored.1, restored.2, restored.3),
                (initial.0, initial.1, initial.2, initial.3)
            );
            assert_eq!(restored.4.id, initial.4.id);
            assert_eq!(restored.4.bounds, initial.4.bounds);
        });
    }
}

#[component(hierarchy:card {image})]
struct CardWithAuthoredImage {
    #[child]
    card: Card,
    #[child]
    image: DataAttributes<CardImage>,
}

#[test]
fn authored_card_image_source_controls_padding_and_edge_radii() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = CardWithAuthoredImage::build(ctx).unwrap();
            scene
                .card
                .configure(ctx, &theme, CardProps::default())
                .unwrap();
            scene.card.width(px(144.0));
            scene.image.root.configure(ctx, &theme).unwrap();
            scene
                .image
                .width(px(80.0))
                .height(px(28.0))
                .margin_left(px(24.0));
            scene.image.automation_id("image");
            let image_id = scene.image.id();
            let frame = |scene: &mut CardWithAuthoredImage, ctx: &mut BuildContext| {
                let snapshot = settled_semantic_snapshot(scene, ctx, (144.0, 180.0)).unwrap();
                let image = snapshot.unique_node_by_automation_id("image").unwrap();
                (
                    image.bounds.y,
                    scene.image.root.root.resolved_border_radius().unwrap(),
                )
            };
            let radius = theme.tokens.get_val().radius * 1.4;

            assert_eq!(
                frame(&mut scene, ctx),
                (0.0, gfx_ui::props::BorderRadius::all(radius))
            );
            scene
                .image
                .set_source_element(ctx, Some(crate::data::SourceElement::Other))
                .unwrap();
            assert_eq!(
                frame(&mut scene, ctx),
                (
                    style.card_spacing(false),
                    gfx_ui::props::BorderRadius::all(0.0)
                ),
            );
            scene.image.set_source_element(ctx, None).unwrap();
            assert_eq!(
                frame(&mut scene, ctx),
                (0.0, gfx_ui::props::BorderRadius::all(radius))
            );
            assert_eq!(scene.image.id(), image_id);
        });
    }
}
