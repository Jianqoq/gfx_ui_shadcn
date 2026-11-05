use super::*;
use crate::data::{Attributes, Provider, Reading};
use gfx_ui::{
    build::Widget,
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
};

#[component(hierarchy:root {bubble {content reactions}})]
struct Scene {
    #[child]
    root: BubbleGroup,
    #[child]
    bubble: Bubble,
    #[child]
    content: BubbleContent,
    #[child]
    reactions: BubbleReactions,
}

#[test]
fn every_bubble_part_publishes_live_source_attributes_without_extra_nodes() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let variant = StateCell::new(BubbleVariant::Default);
        let align = StateCell::new(BubbleAlign::Start);
        let side = StateCell::new(BubbleSide::Bottom);
        s.root.configure(ctx).unwrap();
        s.bubble
            .configure(
                ctx,
                BubbleProps {
                    variant_source: Some(&variant),
                    align_source: Some(&align),
                    ..Default::default()
                },
            )
            .unwrap();
        s.content.configure(ctx, &theme).unwrap();
        s.reactions
            .configure(
                ctx,
                &theme,
                BubbleReactionsProps {
                    side_source: Some(&side),
                    align_source: Some(&align),
                    ..Default::default()
                },
            )
            .unwrap();
        let ids = [s.root.id(), s.bubble.id(), s.content.id(), s.reactions.id()];
        let reading = Reading::new(ctx, std::rc::Weak::new());
        for (v, a, p) in [
            (BubbleVariant::Ghost, BubbleAlign::End, BubbleSide::Top),
            (
                BubbleVariant::Outline,
                BubbleAlign::Start,
                BubbleSide::Bottom,
            ),
        ] {
            variant.set(v);
            align.set(a);
            side.set(p);
            settled_semantic_snapshot(s.as_mut(), ctx, (360., 300.)).unwrap();
            assert_eq!(
                ids,
                [s.root.id(), s.bubble.id(), s.content.id(), s.reactions.id()]
            );
            for (id, slot) in ids.into_iter().zip([
                "bubble-group",
                "bubble",
                "bubble-content",
                "bubble-reactions",
            ]) {
                assert!(reading.matches(ctx, id, "slot", slot));
            }
            assert!(reading.matches(ctx, s.bubble.id(), "variant", v.as_str()));
            assert!(reading.matches(ctx, s.bubble.id(), "align", a.as_str()));
            assert!(reading.matches(ctx, s.reactions.id(), "side", p.as_str()));
            assert!(reading.matches(ctx, s.reactions.id(), "align", a.as_str()));
        }
    });
}

#[test]
fn caller_attribute_overrides_and_reconfiguration_keep_their_own_lifetimes() {
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        let old = StateCell::new(BubbleVariant::Ghost);
        let latest = StateCell::new(BubbleVariant::Muted);
        s.root.configure(ctx).unwrap();
        s.bubble
            .configure(
                ctx,
                BubbleProps {
                    variant_source: Some(&old),
                    ..Default::default()
                },
            )
            .unwrap();
        let alias = Provider::new(ctx, s.bubble.as_ref()).unwrap();
        let attrs = State::new(Attributes::default().with("variant", "caller"));
        alias.bind(ctx, &attrs).unwrap();
        s.bubble
            .configure(
                ctx,
                BubbleProps {
                    variant_source: Some(&latest),
                    ..Default::default()
                },
            )
            .unwrap();
        let reading = Reading::new(ctx, std::rc::Weak::new());
        old.set(BubbleVariant::Destructive);
        latest.set(BubbleVariant::Outline);
        settled_semantic_snapshot(s.as_mut(), ctx, (360., 300.)).unwrap();
        assert!(reading.matches(ctx, s.bubble.id(), "variant", "caller"));
        attrs.set(Attributes::default());
        settled_semantic_snapshot(s.as_mut(), ctx, (360., 300.)).unwrap();
        assert!(reading.matches(ctx, s.bubble.id(), "variant", "outline"));
        old.set(BubbleVariant::Default);
        settled_semantic_snapshot(s.as_mut(), ctx, (360., 300.)).unwrap();
        assert!(reading.matches(ctx, s.bubble.id(), "variant", "outline"));
    });
}
