//! Source reactions have a positive stacking level inside their Bubble.
use gfx_ui_shadcn::{
    bubble::{Bubble, BubbleProps, BubbleReactions, BubbleReactionsProps, BubbleSide},
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        build::Widget,
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    theme::Theme,
};

#[component(hierarchy: root {bubble {reactions {reaction} cover}})]
struct Stack {
    #[child]
    root: Rect,
    #[child]
    bubble: Bubble,
    #[child]
    reactions: BubbleReactions,
    #[child]
    reaction: Button,
    #[child]
    cover: Button,
}

#[test]
fn reactions_keep_pointer_priority_above_later_peers_until_explicitly_covered() {
    with_build_context(|ctx| {
        let mut scene = Stack::build(ctx).unwrap();
        let theme = Theme::default();
        let side = StateCell::new(BubbleSide::Bottom);
        scene
            .root
            .width(px(340.))
            .height(px(240.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(50.));
        scene.bubble.configure(ctx, BubbleProps::default()).unwrap();
        scene.bubble.width(px(180.)).height(px(80.));
        scene
            .reactions
            .configure(
                ctx,
                &theme,
                BubbleReactionsProps {
                    side_source: Some(&side),
                    ..Default::default()
                },
            )
            .unwrap();
        for (button, label) in [(&mut scene.reaction, "Like"), (&mut scene.cover, "Cover")] {
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
        }

        scene.reaction.width(px(52.)).height(px(28.));
        scene
            .cover
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(-36.))
            .width(px(180.))
            .height(px(156.));
        let reaction = scene.reaction.id();
        let cover = scene.cover.id();
        let children = ctx.tree.children(scene.bubble.id()).unwrap();

        for position in [BubbleSide::Bottom, BubbleSide::Top] {
            side.set(position);
            for (layer, expected) in [(0, reaction), (11, cover), (0, reaction)] {
                scene.cover.paint_layer(layer);
                settled_semantic_snapshot(scene.as_mut(), ctx, (340., 240.)).unwrap();
                let b = scene.reaction.get_base().world_bounds();
                let pointer = ((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.);
                let mut hits = BoxHitTestResult::new();
                assert!(scene.hit_test(&mut hits, pointer, None).unwrap());
                let actual = hits
                    .entries()
                    .iter()
                    .find(|entry| entry.target == reaction || entry.target == cover)
                    .expect("reaction or cover at the overlap point")
                    .target;
                assert_eq!(actual, expected, "{position:?}, sibling layer {layer}");
                assert_eq!(ctx.tree.children(scene.bubble.id()).unwrap(), children);
            }
        }
    });
}
