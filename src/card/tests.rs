use super::*;
use crate::test_frames as frames;
use crate::{style::Style, theme::Theme};
use gfx_ui::build::Widget;
use gfx_ui::{
    layout::StyleExt,
    lib::taffy::LengthPercentage,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::StateCell,
};
fn frame(card: &mut Card, ctx: &mut BuildContext) {
    frames::idle(card, ctx, (400.0, 300.0)).unwrap();
}
#[test]
fn an_empty_card_has_no_invented_parts_and_invalid_spacing_is_atomic() {
    with_build_context(|ctx| {
        let mut card = Card::build(ctx).unwrap();
        let theme = Theme::default();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        card.width(px(400.0));
        frame(&mut card, ctx);
        assert_eq!(ctx.tree.node(card.id()).unwrap().child_ids().count(), 0);
        assert_eq!(card.root.get_base().get_size().1, 32.0);
        for spacing in [-1.0, f32::NAN, f32::INFINITY] {
            assert!(
                card.configure(
                    ctx,
                    &theme,
                    CardProps {
                        spacing: Some(spacing),
                        ..Default::default()
                    }
                )
                .is_err()
            );
        }
        frame(&mut card, ctx);
        assert_eq!(card.root.get_base().get_size().1, 32.0);
    });
}
#[test]
fn live_size_requests_a_frame_and_replaced_sources_cannot_publish() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let a = StateCell::new(CardSize::Default);
        let b = StateCell::new(CardSize::Default);
        let mut card = Card::build(ctx).unwrap();
        card.configure(
            ctx,
            &theme,
            CardProps {
                size_source: Some(&a),
                ..Default::default()
            },
        )
        .unwrap();
        frame(&mut card, ctx);
        card.get_base().get_redraw_signal().set(false);
        a.set(CardSize::Sm);
        assert!(card.get_base().get_redraw_signal().get());
        frame(&mut card, ctx);
        assert_eq!(card.root.get_base().get_size().1, 24.0);
        card.configure(
            ctx,
            &theme,
            CardProps {
                size_source: Some(&b),
                ..Default::default()
            },
        )
        .unwrap();
        frame(&mut card, ctx);
        card.get_base().get_redraw_signal().set(false);
        a.set(CardSize::Default);
        assert!(!card.get_base().get_redraw_signal().get());
        b.set(CardSize::Sm);
        assert!(card.get_base().get_redraw_signal().get());
        frame(&mut card, ctx);
        assert_eq!(card.root.get_base().get_size().1, 24.0);
        theme.style.set(Style::Vega);
        frame(&mut card, ctx);
        assert_eq!(card.root.get_base().get_size().1, 32.0);
    });
}
#[test]
fn hidden_and_nested_footers_change_nova_padding_and_removal_restores_it() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        let t = theme.clone();
        let (id, _) = card
            .root
            .handle()
            .push_with::<CardContent, _>(move |content, ctx| {
                content.configure(ctx, &t)?;
                content
                    .root
                    .handle()
                    .push_with::<CardFooter, _>(move |footer, ctx| {
                        footer.configure(ctx, &t, CardSectionProps::default())?;
                        footer.visible(false);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();
        frame(&mut card, ctx);
        assert_eq!(
            ctx.tree.node(card.id()).unwrap().style().padding.bottom,
            LengthPercentage::length(0.0)
        );
        card.root.handle().remove(id).unwrap();
        frame(&mut card, ctx);
        assert_eq!(
            ctx.tree.node(card.id()).unwrap().style().padding.bottom,
            LengthPercentage::length(16.0)
        );
    });
}
#[test]
fn structural_scope_follows_real_reparenting_and_keeps_any_small_ancestor() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut outer = Card::build(ctx).unwrap();
        let mut inner = Card::build(ctx).unwrap();
        let mut title = CardTitle::build(ctx).unwrap();
        outer
            .configure(
                ctx,
                &theme,
                CardProps {
                    size: CardSize::Sm,
                    ..Default::default()
                },
            )
            .unwrap();
        inner.configure(ctx, &theme, CardProps::default()).unwrap();
        title.configure(ctx, &theme).unwrap();
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        ctx.tree.set_children(inner.id(), &[title.id()]).unwrap();
        title.prepare(ctx).unwrap();
        assert!(title.part.as_ref().unwrap().part.facts().get_val().small);
        assert_eq!(
            title.part.as_ref().unwrap().part.facts().get_val().spacing,
            16.0
        );
        ctx.tree.set_children(outer.id(), &[]).unwrap();
        title.prepare(ctx).unwrap();
        assert!(!title.part.as_ref().unwrap().part.facts().get_val().small);
        ctx.tree.set_children(inner.id(), &[]).unwrap();
        title.prepare(ctx).unwrap();
        assert_eq!(
            title.part.as_ref().unwrap().part.facts().get_val().spacing,
            0.0
        );
    });
}
#[test]
fn rejected_footer_candidates_do_not_change_card_selectors_or_leak_layout_nodes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        frame(&mut card, ctx);
        let before = gfx_ui::testing::layout_node_count(ctx);
        let t = theme.clone();
        card.root
            .handle()
            .push_with::<CardFooter, _>(move |footer, ctx| {
                footer.configure(ctx, &t, CardSectionProps::default())?;
                Err(anyhow::anyhow!("rejected caller content").into())
            })
            .unwrap();
        assert!(settled_semantic_snapshot(&mut *card, ctx, (400.0, 300.0)).is_err());
        frame(&mut card, ctx);
        assert_eq!(gfx_ui::testing::layout_node_count(ctx), before);
        assert_eq!(
            ctx.tree.node(card.id()).unwrap().style().padding.bottom,
            LengthPercentage::length(16.0)
        );
    });
}
#[test]
fn foreign_and_retired_part_configuration_is_rejected_before_rebinding() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        with_build_context(|other| {
            assert!(card.configure(other, &theme, CardProps::default()).is_err())
        });
        ctx.remove(card.id()).unwrap();
        assert!(card.configure(ctx, &theme, CardProps::default()).is_err());
    });
}

#[test]
fn caller_padding_and_descendant_font_overrides_survive_structural_changes() {
    use gfx_ui::elements::Text;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut card = Card::build(ctx).unwrap();
        card.configure(
            ctx,
            &theme,
            CardProps {
                size: CardSize::Sm,
                ..Default::default()
            },
        )
        .unwrap();
        card.root.pad_bottom(px(7.0));
        let t = theme.clone();
        card.root
            .handle()
            .push_with::<CardTitle, _>(move |title, ctx| {
                title.configure(ctx, &t)?;
                title
                    .root
                    .handle()
                    .push_with::<Text, _>(|text, _| {
                        text.text("Caller font".to_owned())
                            .font_size(23.0)
                            .line_height(31.5)
                            .automation_id("custom-font");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();
        let first = frames::idle(&mut *card, ctx, (400.0, 300.0)).unwrap();
        let text = first.unique_node_by_automation_id("custom-font").unwrap();
        let id = text.id;
        assert_eq!(text.bounds.height, 31.5);
        let t = theme.clone();
        card.root
            .handle()
            .push_with::<CardFooter, _>(move |footer, ctx| {
                footer.configure(ctx, &t, CardSectionProps::default())
            })
            .unwrap();
        let next = frames::idle(&mut *card, ctx, (400.0, 300.0)).unwrap();
        let text = next.unique_node_by_automation_id("custom-font").unwrap();
        assert_eq!(text.id, id);
        assert_eq!(text.bounds.height, 31.5);
        assert_eq!(
            ctx.tree.node(card.id()).unwrap().style().padding.bottom,
            LengthPercentage::length(7.0)
        );
    });
}
