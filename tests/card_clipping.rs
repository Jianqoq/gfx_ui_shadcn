//! Regression for arbitrary external hierarchy crossing a Card alias's rounded root clip.
use gfx_ui_shadcn::{
    card::{Card, CardProps},
    gfx_ui::{
        self,
        build::Widget,
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{Mode, Theme},
};

#[component(hierarchy:card {content})]
struct ExternalCard {
    #[child]
    card: Card,
    #[child]
    content: Rect,
}

#[test]
fn card_rounding_clips_external_static_content_without_a_second_boundary() {
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                let theme = Theme::new(mode, style);
                let mut card = ExternalCard::build(ctx).unwrap();
                card.card
                    .configure(ctx, &theme, CardProps::default())
                    .unwrap();
                card.card.width(px(100.0)).height(px(100.0));
                card.content
                    .position(absolute())
                    .inset_left(px(0.0))
                    .inset_top(px(0.0))
                    .width(px(120.0))
                    .height(px(120.0));
                let content = card.content.id();
                settled_semantic_snapshot(&mut *card, ctx, (200.0, 200.0)).unwrap();
                // The actual Card surface owns overflow, including children authored beyond its
                // internal DynChildren host. Requiring a caller's second #[clip] hid the root cause.
                for point in [(110.0, 50.0), (0.5, 0.5)] {
                    let mut hits = BoxHitTestResult::default();
                    card.hit_test(&mut hits, point, None).unwrap();
                    assert!(
                        hits.entries().iter().all(|e| e.target != content),
                        "{style:?}/{mode:?}: Card child escaped at {point:?}"
                    );
                }
                let mut hits = BoxHitTestResult::default();
                card.hit_test(&mut hits, (50.0, 50.0), None).unwrap();
                assert!(hits.entries().iter().any(|e| e.target == content));
                // An explicit caller override still changes the real boundary without remounting.
                card.card.root.clip_children(false);
                let mut hits = BoxHitTestResult::default();
                card.hit_test(&mut hits, (110.0, 50.0), None).unwrap();
                assert!(hits.entries().iter().any(|e| e.target == content));
                assert_eq!(card.content.id(), content);
            });
        }
    }
}
