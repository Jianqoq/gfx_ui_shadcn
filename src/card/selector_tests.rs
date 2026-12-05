use super::*;
use crate::data::{Attributes, DataAttributes, Presence};
use gfx_ui::{
    build::Widget,
    elements::Rect,
    layout::StyleExt,
    testing::with_build_context,
    var::{State, StateCell},
};

#[test]
fn custom_slots_drive_parent_selectors_even_when_the_nodes_are_hidden() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        let mut header = CardHeader::build(ctx).unwrap();
        let wrapper = Rect::build(ctx).unwrap();
        let mut custom = DataAttributes::<Rect>::build(ctx).unwrap();
        let mut footer = DataAttributes::<CardFooter>::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        header
            .configure(ctx, &theme, CardSectionProps::default())
            .unwrap();
        footer
            .root
            .configure(ctx, &theme, CardSectionProps::default())
            .unwrap();
        custom.visible(false);
        let custom_slot = State::new(Attributes::default().with("slot", "card-action"));
        let footer_slot = State::new(Attributes::default().with("slot", "other"));
        custom.configure(ctx, &custom_slot).unwrap();
        footer.configure(ctx, &footer_slot).unwrap();
        ctx.tree
            .set_children(card.id(), &[header.id(), footer.id()])
            .unwrap();
        ctx.tree.set_children(header.id(), &[wrapper.id()]).unwrap();
        ctx.tree.set_children(wrapper.id(), &[custom.id()]).unwrap();

        let header_facts = header.part.as_ref().unwrap().part.facts();
        let card_facts = card.part.as_ref().unwrap().part.facts();
        card.prepare(ctx).unwrap();
        assert!(header_facts.get_val().action);
        assert!(!header_facts.get_val().description);
        assert!(!card_facts.get_val().footer);

        custom_slot.set(Attributes::default().with("slot", "card-description"));
        card.prepare(ctx).unwrap();
        assert!(!header_facts.get_val().action);
        assert!(header_facts.get_val().description);

        custom_slot.set(Attributes::default().with("slot", "card-footer"));
        card.prepare(ctx).unwrap();
        assert!(!header_facts.get_val().description);
        assert!(card_facts.get_val().footer);

        custom_slot.set(Attributes::default());
        footer_slot.set(Attributes::default());
        card.prepare(ctx).unwrap();
        assert!(
            card_facts.get_val().footer,
            "the typed footer's default slot is restored"
        );
    });
}

#[test]
fn effective_size_controls_card_spacing_and_named_ancestor_title_style() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut outer = DataAttributes::<Card>::build(ctx).unwrap();
        let mut inner = DataAttributes::<Card>::build(ctx).unwrap();
        let mut title = CardTitle::build(ctx).unwrap();
        let live_size = StateCell::new(CardSize::Default);
        outer
            .root
            .configure(
                ctx,
                &theme,
                CardProps {
                    size_source: Some(&live_size),
                    ..Default::default()
                },
            )
            .unwrap();
        inner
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
        title.configure(ctx, &theme).unwrap();
        let outer_attrs = State::new(Attributes::default().with("size", "sm"));
        let inner_attrs = State::new(Attributes::default().with("size", "default"));
        outer.configure(ctx, &outer_attrs).unwrap();
        inner.configure(ctx, &inner_attrs).unwrap();
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        ctx.tree.set_children(inner.id(), &[title.id()]).unwrap();
        let outer_facts = outer.root.part.as_ref().unwrap().part.facts();
        let inner_facts = inner.root.part.as_ref().unwrap().part.facts();
        let title_facts = title.part.as_ref().unwrap().part.facts();

        title.prepare(ctx).unwrap();
        assert_eq!(outer_facts.get_val().spacing, 12.0);
        assert_eq!(inner_facts.get_val().spacing, 16.0);
        assert_eq!(title_facts.get_val().spacing, 16.0);
        assert!(title_facts.get_val().small);

        live_size.set(CardSize::Sm);
        outer_attrs.set(Attributes::default().with("size", ""));
        title.prepare(ctx).unwrap();
        assert_eq!(outer_facts.get_val().spacing, 16.0);
        assert!(!title_facts.get_val().small);

        outer_attrs.set(Attributes::default());
        title.prepare(ctx).unwrap();
        assert_eq!(outer_facts.get_val().spacing, 12.0);
        assert!(title_facts.get_val().small);

        let fake_group = DataAttributes::<Rect>::build(ctx).unwrap();
        fake_group
            .configure(
                ctx,
                &State::new(
                    Attributes::default()
                        .with("slot", "card")
                        .with("size", "sm"),
                ),
            )
            .unwrap();
        ctx.tree.set_children(inner.id(), &[]).unwrap();
        ctx.tree
            .set_children(fake_group.id(), &[title.id()])
            .unwrap();
        title.prepare(ctx).unwrap();
        assert!(
            !title_facts.get_val().small,
            "a raw slot does not add the Card group style"
        );
        assert_eq!(title_facts.get_val().spacing, 0.0);
    });
}

#[test]
fn source_text_and_assembly_hosts_do_not_interrupt_card_image_edges() {
    use crate::{
        data::{Provider, Reading},
        prose::TextNode,
    };
    use std::rc::Rc;

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        let mut image = CardImage::build(ctx).unwrap();
        let mut caption = TextNode::build(ctx).unwrap();
        let mut credit = TextNode::build(ctx).unwrap();
        let assembly = Rect::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        image.configure(ctx, &theme).unwrap();
        caption.set_text("Literal source text").unwrap();
        credit.set_text("Image credit").unwrap();
        let _assembly = Provider::children_host(ctx, assembly.as_ref()).unwrap();
        ctx.tree
            .set_children(card.id(), &[caption.id(), assembly.id(), credit.id()])
            .unwrap();
        ctx.tree.set_children(assembly.id(), &[image.id()]).unwrap();
        let facts = card.part.as_ref().unwrap().part.facts();

        card.prepare(ctx).unwrap();
        assert!(facts.get_val().leading_image);
        let reader = Reading::new(ctx, Rc::downgrade(&card.get_base().get_redraw_signal()));
        assert_eq!(
            reader.source_child_edges(ctx, card.id()).unwrap(),
            Some((image.id(), image.id()))
        );
        let authored = Provider::new(ctx, assembly.as_ref()).unwrap();
        card.prepare(ctx).unwrap();
        assert!(!facts.get_val().leading_image);
        assert_eq!(
            reader.source_child_edges(ctx, card.id()).unwrap(),
            Some((assembly.id(), assembly.id()))
        );
        drop(authored);
        card.prepare(ctx).unwrap();
        assert!(facts.get_val().leading_image);
    });
}

#[test]
fn absent_siblings_do_not_block_the_leading_image_but_a_hidden_element_does() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        let mut prior = Rect::build(ctx).unwrap();
        let mut image = CardImage::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        image.configure(ctx, &theme).unwrap();
        prior.visible(false);
        let present = StateCell::new(false);
        let _presence = Presence::new(ctx, prior.as_ref(), &present).unwrap();
        ctx.tree
            .set_children(card.id(), &[prior.id(), image.id()])
            .unwrap();
        let facts = card.part.as_ref().unwrap().part.facts();

        card.prepare(ctx).unwrap();
        assert!(facts.get_val().leading_image);
        present.set(true);
        card.prepare(ctx).unwrap();
        assert!(!facts.get_val().leading_image);
        present.set(false);
        card.prepare(ctx).unwrap();
        assert!(facts.get_val().leading_image);
    });
}

#[test]
fn an_authored_image_tag_matches_even_without_the_card_image_helper() {
    use crate::data::SourceElement;

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        let mut custom = DataAttributes::<Rect>::build(ctx).unwrap();
        let wrapper = Rect::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        custom.visible(false);
        custom
            .set_source_element(ctx, Some(SourceElement::Image))
            .unwrap();
        let facts = card.part.as_ref().unwrap().part.facts();

        ctx.tree
            .set_children(card.id(), &[custom.id(), wrapper.id()])
            .unwrap();
        card.prepare(ctx).unwrap();
        assert!(
            facts.get_val().leading_image,
            "a hidden source image still matches"
        );

        ctx.tree.set_children(card.id(), &[wrapper.id()]).unwrap();
        ctx.tree.set_children(wrapper.id(), &[custom.id()]).unwrap();
        card.prepare(ctx).unwrap();
        assert!(
            !facts.get_val().leading_image,
            "a nested source image is not direct"
        );

        ctx.tree.set_children(wrapper.id(), &[]).unwrap();
        ctx.tree
            .set_children(card.id(), &[wrapper.id(), custom.id()])
            .unwrap();
        card.prepare(ctx).unwrap();
        assert!(
            !facts.get_val().leading_image,
            "a trailing image keeps the normal top padding"
        );
    });
}
