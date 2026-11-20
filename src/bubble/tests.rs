mod navigation_source_tags;
mod selectors;

use super::*;
use crate::data::{Attributes, Provider, Reading};
use crate::theme::Theme;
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

#[component(hierarchy: message {wrapper {bubble}})]
struct MessageAlignedBubble {
    #[child]
    message: crate::message::Message,
    #[child]
    wrapper: DynChildren,
    #[child]
    bubble: Bubble,
}

#[test]
fn message_group_aligns_real_bubble_across_wrapper_and_live_source_overrides() {
    use crate::message::{MessageAlign, MessageProps};
    use gfx_ui::{layout::StyleExt, prelude::*};

    with_build_context(|ctx| {
        let mut scene = MessageAlignedBubble::build(ctx).unwrap();
        let message_align = StateCell::new(MessageAlign::Start);
        let bubble_align = StateCell::new(BubbleAlign::Start);
        scene
            .message
            .configure(
                ctx,
                &Theme::default(),
                MessageProps {
                    align_source: Some(&message_align),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .bubble
            .configure(
                ctx,
                BubbleProps {
                    align_source: Some(&bubble_align),
                    ..Default::default()
                },
            )
            .unwrap();
        scene.wrapper.width(px(240.)).flex_direction(flex_column());
        scene.bubble.width(px(120.)).height(px(20.));

        // A named group is carried by the Message root, even if its data-slot is renamed.
        let message_attrs = State::new(Attributes::default().with("slot", "conversation"));
        let message_provider = Provider::new(ctx, scene.message.as_ref()).unwrap();
        message_provider.bind(ctx, &message_attrs).unwrap();
        // An unrelated wrapper with matching attributes is not a .group/message.
        let fake_group = Provider::new(ctx, scene.wrapper.as_ref()).unwrap();
        fake_group
            .bind(
                ctx,
                &State::new(
                    Attributes::default()
                        .with("slot", "message")
                        .with("align", "end"),
                ),
            )
            .unwrap();
        let bubble_id = scene.bubble.id();
        for (message, bubble, authored_end, expected) in [
            (MessageAlign::Start, BubbleAlign::Start, false, 0.),
            (MessageAlign::End, BubbleAlign::Start, false, 120.),
            (MessageAlign::Start, BubbleAlign::End, false, 120.),
            (MessageAlign::Start, BubbleAlign::Start, true, 120.),
            (MessageAlign::Start, BubbleAlign::Start, false, 0.),
        ] {
            message_align.set(message);
            bubble_align.set(bubble);
            let mut attrs = Attributes::default().with("slot", "conversation");
            if authored_end {
                attrs = attrs.with("align", "end");
            }
            message_attrs.set(attrs);
            settled_semantic_snapshot(scene.as_mut(), ctx, (400., 300.)).unwrap();
            assert_eq!(scene.bubble.id(), bubble_id);
            assert_eq!(
                ctx.tree.layout(bubble_id).unwrap().location.x,
                expected,
                "Message {message:?}, Bubble {bubble:?}, authored alignment {authored_end}"
            );
        }

        message_align.set(MessageAlign::End);
        let portal =
            crate::data::source::Portal::new(ctx, scene.message.as_ref(), scene.wrapper.as_ref())
                .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (400., 300.)).unwrap();
        assert_eq!(ctx.tree.layout(bubble_id).unwrap().location.x, 0.);
        drop(portal);
        settled_semantic_snapshot(scene.as_mut(), ctx, (400., 300.)).unwrap();
        assert_eq!(ctx.tree.layout(bubble_id).unwrap().location.x, 120.);
    });
}

#[component(hierarchy: bubble {reactions {impostor wrapper {surface {button}}}})]
struct ReactionButtons {
    #[child]
    bubble: Bubble,
    #[child]
    reactions: BubbleReactions,
    #[child]
    impostor: crate::data::DataAttributes,
    #[child]
    wrapper: DynChildren,
    #[child]
    surface: DynChildren,
    #[child]
    button: crate::data::DataAttributes<crate::button::Button>,
}

#[test]
fn reaction_padding_follows_physical_button_descendants() {
    use crate::{
        button::{ButtonEvents, ButtonProps},
        data::{Presence, source::Portal},
    };
    use gfx_ui::{layout::StyleExt, lib::taffy::Display, prelude::*, semantics::SemanticRole};

    with_build_context(|ctx| {
        let mut scene = ReactionButtons::build(ctx).unwrap();
        let theme = Theme::default();
        scene.bubble.configure(ctx, BubbleProps::default()).unwrap();
        scene
            .reactions
            .configure(ctx, &theme, BubbleReactionsProps::default())
            .unwrap();
        scene
            .impostor
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "button")),
            )
            .unwrap();
        scene
            .impostor
            .width(px(20.))
            .height(px(12.))
            .semantic_role(SemanticRole::Button);

        let disabled = StateCell::new(false);
        scene
            .button
            .root
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Like",
                    disabled: Some(&disabled),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        scene
            .button
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "reaction")),
            )
            .unwrap();
        let present = StateCell::new(false);
        let _presence = Presence::new(ctx, scene.button.as_ref(), &present).unwrap();
        let check = |scene: &mut ReactionButtons, ctx: &mut BuildContext, expected: (f32, f32)| {
            settled_semantic_snapshot(scene, ctx, (320., 180.)).unwrap();
            let inset = ctx.tree.layout(scene.reactions.id()).unwrap().padding;
            assert_eq!((inset.left, inset.top), expected);
            assert_eq!((inset.right, inset.bottom), expected);
        };

        check(scene.as_mut(), ctx, (6., 2.));
        present.set(true);
        check(scene.as_mut(), ctx, (0., 0.));
        scene
            .button
            .set_source_element(ctx, Some(crate::data::SourceElement::Other))
            .unwrap();
        check(scene.as_mut(), ctx, (6., 2.));
        scene.button.set_source_element(ctx, None).unwrap();
        check(scene.as_mut(), ctx, (0., 0.));
        disabled.set(true);
        check(scene.as_mut(), ctx, (0., 0.));

        // CSS element matching is independent of display and interaction availability.
        scene.button.display(Display::None);
        check(scene.as_mut(), ctx, (0., 0.));
        scene.button.display(Display::Flex);

        let portal = Portal::new(ctx, scene.wrapper.as_ref(), scene.surface.as_ref()).unwrap();
        check(scene.as_mut(), ctx, (6., 2.));
        drop(portal);
        check(scene.as_mut(), ctx, (0., 0.));
        present.set(false);
        check(scene.as_mut(), ctx, (6., 2.));
        scene
            .impostor
            .set_source_element(ctx, Some(crate::data::SourceElement::Button))
            .unwrap();
        check(scene.as_mut(), ctx, (0., 0.));
        scene.impostor.set_source_element(ctx, None).unwrap();
        check(scene.as_mut(), ctx, (6., 2.));
    });
}
