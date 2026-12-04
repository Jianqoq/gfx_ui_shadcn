//! Regression for arbitrary external hierarchy crossing a Card alias's rounded root clip.
use gfx_ui_shadcn::{
    card::{Card, CardHeader, CardProps, CardSectionProps},
    gfx_ui::{
        self,
        build::Widget,
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        layout::StyleExt,
        lib::taffy::Position,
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
fn card_rounding_clips_its_positioned_content_when_it_is_the_containing_block() {
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                let theme = Theme::new(mode, style);
                let mut card = ExternalCard::build(ctx).unwrap();
                card.card.position(Position::Relative);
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
                settled_semantic_snapshot(&mut *card, ctx, (200.0, 200.0)).unwrap();
                let mut hits = BoxHitTestResult::default();
                card.hit_test(&mut hits, (110.0, 50.0), None).unwrap();
                assert!(hits.entries().iter().any(|e| e.target == content));
                assert_eq!(card.content.id(), content);
            });
        }
    }
}

#[component(hierarchy:parent {card {content}})]
struct ConstrainedCard {
    #[child]
    parent: Rect,
    #[child]
    card: Card,
    #[child]
    content: Rect,
}

#[component(hierarchy:parent {card {header {nested} direct}})]
struct PositionedCard {
    #[child]
    parent: Rect,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    nested: Rect,
    #[child]
    direct: Rect,
}

#[test]
fn positioned_card_child_only_escapes_when_its_containing_block_is_outside() {
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                let mut scene = PositionedCard::build(ctx).unwrap();
                let theme = Theme::new(mode, style);
                scene.parent.width(px(240.)).height(px(160.));
                scene
                    .card
                    .margin_left(px(24.))
                    .width(px(80.))
                    .height(px(72.));
                scene
                    .card
                    .configure(ctx, &theme, CardProps::default())
                    .unwrap();
                scene
                    .header
                    .configure(ctx, &theme, CardSectionProps::default())
                    .unwrap();
                for (target, name, top) in [
                    (scene.direct.as_mut(), "direct", 30.),
                    (scene.nested.as_mut(), "nested", 50.),
                ] {
                    target
                        .position(Position::Absolute)
                        .inset_left(px(114.))
                        .inset_top(px(top))
                        .width(px(16.))
                        .height(px(12.))
                        .automation_id(name);
                }
                let direct = scene.direct.id();
                let nested = scene.nested.id();

                // The installed browser Card and Header are both static. Verify their child
                // coordinates, hit order and caller overrides across the same mounted tree.
                for (position, left, expected) in [
                    (None, 114., true),
                    (Some(Position::Relative), 138., false),
                    (Some(Position::Static), 114., true),
                ] {
                    if let Some(position) = position {
                        scene.card.position(position);
                        scene
                            .card
                            .configure(ctx, &theme, CardProps::default())
                            .unwrap();
                    }
                    let semantics =
                        settled_semantic_snapshot(&mut *scene, ctx, (240., 160.)).unwrap();
                    for (target, name, top) in [(direct, "direct", 30.), (nested, "nested", 50.)] {
                        let node = semantics.unique_node_by_automation_id(name).unwrap();
                        assert_eq!((node.bounds.x, node.bounds.y), (left, top), "{name}");
                        let point = (left + 4., top + 4.);
                        let mut hits = BoxHitTestResult::default();
                        scene.hit_test(&mut hits, point, None).unwrap();
                        assert_eq!(
                            hits.entries().iter().any(|entry| entry.target == target),
                            expected,
                            "{style:?}/{mode:?}/{position:?}/{name}: hit at {point:?}",
                        );
                    }
                }
            });
        }
    }
}

#[test]
fn card_overflow_hidden_allows_a_flex_or_grid_item_to_shrink_on_both_axes() {
    use gfx_ui::lib::taffy::{Display, FlexDirection, Overflow};

    for style in [Style::Nova, Style::Vega] {
        for (display, direction) in [
            (Display::Flex, FlexDirection::Row),
            (Display::Flex, FlexDirection::Column),
            (Display::Grid, FlexDirection::Row),
        ] {
            with_build_context(|ctx| {
                let mut scene = ConstrainedCard::build(ctx).unwrap();
                scene
                    .parent
                    .width(px(96.))
                    .height(px(80.))
                    .display(display)
                    .flex_direction(direction);
                scene
                    .card
                    .configure(ctx, &Theme::new(Mode::Light, style), CardProps::default())
                    .unwrap();
                scene
                    .content
                    .width(px(200.))
                    .height(px(144.))
                    .flex_shrink(0.);
                let card = scene.card.id();
                let content = scene.content.id();
                settled_semantic_snapshot(&mut *scene, ctx, (320., 240.)).unwrap();

                assert_eq!(
                    ctx.tree.node(card).unwrap().size(),
                    (96., 80.),
                    "{style:?} {display:?} {direction:?}: the overflowing child expanded the Card",
                );
                assert_eq!(ctx.tree.node(content).unwrap().size(), (200., 144.));

                // A caller's explicit overflow-visible declaration restores the automatic
                // content minimum without changing the authored child or the Card's identity.
                scene
                    .card
                    .overflow_x(Overflow::Visible)
                    .overflow_y(Overflow::Visible);
                settled_semantic_snapshot(&mut *scene, ctx, (320., 240.)).unwrap();
                let (width, height) = ctx.tree.node(card).unwrap().size();
                match (display, direction) {
                    (Display::Flex, FlexDirection::Row) => assert_eq!((width, height), (200., 80.)),
                    (Display::Flex, FlexDirection::Column) => assert_eq!(
                        (width, height),
                        (96., 144. + 2. * style.card_spacing(false)),
                    ),
                    (Display::Grid, _) => assert_eq!(
                        (width, height),
                        (200., 144. + 2. * style.card_spacing(false)),
                    ),
                    _ => unreachable!(),
                }
            });
        }
    }
}
