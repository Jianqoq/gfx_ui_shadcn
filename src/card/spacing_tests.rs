use super::*;
use crate::{style::Style, test_frames as frames, theme::Mode};
use gfx_ui::{
    build::Widget, elements::Rect, layout::StyleExt, lib::taffy::LengthPercentageAuto, prelude::*,
    testing::with_build_context,
};

#[component(hierarchy:card {
    header {heading}
    content {bleed}
    footer {note}
})]
struct EdgeCard {
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    heading: Rect,
    #[child]
    content: CardContent,
    #[child]
    bleed: Rect,
    #[child]
    footer: CardFooter,
    #[child]
    note: Rect,
}

#[test]
fn live_spacing_drives_edge_to_edge_content_and_footer_without_remounting() {
    for (style, themed) in [(Style::Nova, 16.0), (Style::Vega, 24.0)] {
        with_build_context(|ctx| {
            let mut scene = EdgeCard::build(ctx).unwrap();
            let theme = Theme::new(Mode::Light, style);
            let source = StateCell::new(CardSpacing::default());
            scene
                .card
                .configure(
                    ctx,
                    &theme,
                    CardProps {
                        spacing_source: Some(&source),
                        ..Default::default()
                    },
                )
                .unwrap();
            scene
                .header
                .configure(ctx, &theme, CardSectionProps { border: true })
                .unwrap();
            scene.content.configure(ctx, &theme).unwrap();
            scene
                .footer
                .configure(ctx, &theme, CardSectionProps { border: true })
                .unwrap();
            scene.card.width(px(320.0)).automation_id("card");
            scene.header.automation_id("header");
            scene.heading.height(px(20.0)).automation_id("heading");
            scene.content.automation_id("content");
            scene.bleed.height(px(64.0)).automation_id("bleed");
            scene.footer.automation_id("footer");
            scene
                .note
                .width(px(72.0))
                .height(px(20.0))
                .automation_id("note");

            let spacing = scene.content.resolved_spacing();
            let negative = DerivedCell::computed_eq([spacing.dependency()], move || {
                LengthPercentageAuto::length(-spacing.get_val())
            });
            scene.content.margin_bottom(&negative);
            scene.bleed.margin_left(&negative).margin_right(&negative);
            let mut original = None;
            for (value, expected) in [
                (CardSpacing::default(), themed),
                (CardSpacing::pixels(32.0).unwrap(), 32.0),
                (CardSpacing::pixels(0.0).unwrap(), 0.0),
                (CardSpacing::default(), themed),
            ] {
                source.set_if_changed(value);
                let snapshot = frames::idle(scene.as_mut(), ctx, (320.0, 500.0)).unwrap();
                let node = |id| snapshot.unique_node_by_automation_id(id).unwrap();
                let ids = [
                    "card", "header", "heading", "content", "bleed", "footer", "note",
                ]
                .map(|id| node(id).id);
                assert_eq!(*original.get_or_insert(ids), ids);
                let card = node("card").bounds;
                let header = node("header").bounds;
                let content = node("content").bounds;
                let bleed = node("bleed").bounds;
                let footer = node("footer").bounds;
                assert_eq!(header.y - card.y, expected);
                assert_eq!(node("heading").bounds.x - card.x, expected);
                assert_eq!(content.y - (header.y + header.height), expected);
                assert_eq!(bleed.x, card.x);
                assert_eq!(bleed.width, card.width);
                assert_eq!(footer.y, bleed.y + bleed.height);
                assert_eq!(node("note").bounds.x - card.x, expected);
                assert_eq!(scene.card.resolved_spacing().get_val(), expected);
                assert_eq!(scene.header.resolved_spacing().get_val(), expected);
                assert_eq!(scene.footer.resolved_spacing().get_val(), expected);
            }
        });
    }
}

#[test]
fn live_spacing_restores_size_defaults_and_follows_the_nearest_card() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let size = StateCell::new(CardSize::Sm);
        let original = StateCell::new(CardSpacing::pixels(32.0).unwrap());
        let replacement = StateCell::new(CardSpacing::pixels(20.0).unwrap());
        let mut outer = Card::build(ctx).unwrap();
        let mut inner = Card::build(ctx).unwrap();
        let mut content = CardContent::build(ctx).unwrap();
        outer
            .configure(
                ctx,
                &theme,
                CardProps {
                    size_source: Some(&size),
                    spacing_source: Some(&original),
                    ..Default::default()
                },
            )
            .unwrap();
        inner.configure(ctx, &theme, CardProps::default()).unwrap();
        content.configure(ctx, &theme).unwrap();
        let spacing = content.resolved_spacing();
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        ctx.tree.set_children(inner.id(), &[content.id()]).unwrap();
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 16.0);
        ctx.tree.set_children(inner.id(), &[]).unwrap();
        ctx.tree
            .set_children(outer.id(), &[inner.id(), content.id()])
            .unwrap();
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 32.0);

        outer
            .configure(
                ctx,
                &theme,
                CardProps {
                    size_source: Some(&size),
                    spacing: Some(36.0),
                    spacing_source: Some(&replacement),
                    ..Default::default()
                },
            )
            .unwrap();
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 20.0);
        let redraw = outer.get_base().get_redraw_signal();
        redraw.set(false);
        original.set(CardSpacing::pixels(48.0).unwrap());
        assert!(!redraw.get());
        assert!(CardSpacing::pixels(f32::NAN).is_err());
        assert_eq!(spacing.get_val(), 20.0);

        replacement.set(CardSpacing::default());
        assert!(redraw.get());
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 12.0);
        theme.style.set(Style::Vega);
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 16.0);
        size.set(CardSize::Default);
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 24.0);
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        content.prepare(ctx).unwrap();
        assert_eq!(spacing.get_val(), 0.0);
    });
}
