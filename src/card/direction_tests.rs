use super::*;
use crate::{
    direction::{Direction, DirectionProvider},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    test_frames as frames,
    theme::Mode,
};
use gfx_ui::{
    build::Widget,
    elements::{Rect, Text},
    layout::StyleExt,
    prelude::*,
    testing::with_build_context,
    text::TextStyle,
};

#[component(hierarchy:layout {
    keyboard {
        card {
            header { title {heading} description {copy} action {edit} }
            footer {first second}
        }
    }
})]
struct Scene {
    #[child]
    layout: LayoutDirectionProvider<Rect>,
    #[child]
    keyboard: DirectionProvider<Rect>,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Rect,
    #[child]
    description: CardDescription,
    #[child]
    copy: Rect,
    #[child]
    action: CardAction,
    #[child]
    edit: Rect,
    #[child]
    footer: CardFooter,
    #[child]
    first: Rect,
    #[child]
    second: Rect,
}

#[test]
fn authored_layout_direction_mirrors_card_tracks_and_footer_without_remounting() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let theme = Theme::new(Mode::Light, style);
            let layout = StateCell::new(LayoutDirection::Ltr);
            let keyboard = StateCell::new(Direction::Rtl);
            scene.layout.configure(ctx, &layout).unwrap();
            scene.keyboard.configure(ctx, Some(&keyboard)).unwrap();
            scene.layout.width(px(360.0));
            scene
                .card
                .configure(ctx, &theme, CardProps::default())
                .unwrap();
            scene
                .header
                .configure(ctx, &theme, CardSectionProps::default())
                .unwrap();
            scene.title.configure(ctx, &theme).unwrap();
            scene.description.configure(ctx, &theme).unwrap();
            scene.action.configure(ctx, &theme).unwrap();
            scene
                .footer
                .configure(ctx, &theme, CardSectionProps::default())
                .unwrap();
            scene.heading.width(px(120.0)).height(px(20.0));
            scene.copy.width(px(100.0)).height(px(20.0));
            scene.edit.width(px(40.0)).height(px(30.0));
            scene.first.width(px(45.0)).height(px(30.0));
            scene.second.width(px(63.0)).height(px(30.0));
            scene.footer.gap(px(6.0));
            scene.card.automation_id("card");
            scene.title.automation_id("title");
            scene.description.automation_id("description");
            scene.action.automation_id("action");
            scene.first.automation_id("first");
            scene.second.automation_id("second");

            let mut original = None;
            for direction in [
                LayoutDirection::Ltr,
                LayoutDirection::Rtl,
                LayoutDirection::Ltr,
            ] {
                layout.set_if_changed(direction);
                let snapshot = frames::idle(scene.as_mut(), ctx, (360.0, 340.0)).unwrap();
                let get = |id| snapshot.unique_node_by_automation_id(id).unwrap();
                let ids = ["card", "title", "description", "action", "first", "second"]
                    .map(|id| get(id).id);
                assert_eq!(*original.get_or_insert(ids), ids);
                let x = |id| get(id).bounds.x;
                let rtl = direction == LayoutDirection::Rtl;
                assert_eq!(x("action") < x("title"), rtl, "{style:?} Header");
                assert_eq!(x("action") < x("description"), rtl);
                assert_eq!(x("second") < x("first"), rtl, "{style:?} Footer");
            }

            scene.header.layout_direction(LayoutDirection::Ltr);
            layout.set(LayoutDirection::Rtl);
            let snapshot = frames::idle(scene.as_mut(), ctx, (360.0, 340.0)).unwrap();
            let x = |id| snapshot.unique_node_by_automation_id(id).unwrap().bounds.x;
            assert!(x("action") > x("title"), "caller Header direction");
            assert!(x("second") < x("first"), "Footer still inherits direction");
        });
    }
}

#[test]
fn card_direction_scope_follows_reparenting_and_retires_replaced_sources() {
    with_build_context(|ctx| {
        let mut rtl = LayoutDirectionProvider::<Rect>::build(ctx).unwrap();
        let mut ltr = LayoutDirectionProvider::<Rect>::build(ctx).unwrap();
        let mut header = CardHeader::build(ctx).unwrap();
        let original = StateCell::new(LayoutDirection::Ltr);
        let replacement = StateCell::new(LayoutDirection::Rtl);
        rtl.configure(ctx, LayoutDirection::Rtl).unwrap();
        ltr.configure(ctx, &original).unwrap();
        header
            .configure(ctx, &Theme::default(), CardSectionProps::default())
            .unwrap();
        let reading = header.part.as_ref().unwrap().layout_direction();

        ctx.tree.set_children(rtl.id(), &[header.id()]).unwrap();
        header.prepare(ctx).unwrap();
        assert_eq!(reading.get_val(), Some(LayoutDirection::Rtl));

        ctx.tree.set_children(rtl.id(), &[]).unwrap();
        ctx.tree.set_children(ltr.id(), &[header.id()]).unwrap();
        header.prepare(ctx).unwrap();
        assert_eq!(reading.get_val(), Some(LayoutDirection::Ltr));

        ltr.configure(ctx, &replacement).unwrap();
        original.set(LayoutDirection::Rtl);
        original.set(LayoutDirection::Ltr);
        assert_eq!(reading.get_val(), Some(LayoutDirection::Rtl));
        replacement.set(LayoutDirection::Ltr);
        assert_eq!(reading.get_val(), Some(LayoutDirection::Ltr));

        ctx.tree.set_children(ltr.id(), &[]).unwrap();
        header.prepare(ctx).unwrap();
        assert_eq!(reading.get_val(), None);
    });
}

#[component(hierarchy:card { content { text } })]
struct AuthoredContent {
    #[child]
    card: LayoutDirectionProvider<Card>,
    #[child]
    content: CardContent,
    #[child]
    text: Text,
}

#[test]
fn card_content_keeps_caller_typography_inside_an_rtl_card() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = AuthoredContent::build(ctx).unwrap();
        scene
            .card
            .root
            .configure(ctx, &theme, CardProps::default())
            .unwrap();
        scene.card.configure(ctx, LayoutDirection::Rtl).unwrap();
        scene.card.width(px(360.0));
        ctx.provide_text_style(
            scene.content.id(),
            TextStyle {
                font_size: Some(19.0),
                line_height: Some(29.0.into()),
                ..Default::default()
            },
        )
        .unwrap();
        scene.content.configure(ctx, &theme).unwrap();
        scene
            .text
            .text("Caller typography".to_owned())
            .automation_id("caller-text");
        let snapshot = frames::idle(scene.as_mut(), ctx, (360.0, 300.0)).unwrap();
        let text = snapshot
            .unique_node_by_automation_id("caller-text")
            .unwrap();
        assert_eq!(text.bounds.height, 29.0);
    });
}
