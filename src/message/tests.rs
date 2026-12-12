use super::*;
use crate::{
    data::{Attributes, Provider},
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    build::Widget,
    elements::{Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::{State, StateCell},
};
#[component(hierarchy:root {message {avatar {face} content {header {name} plain tagged footer {time}}}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    message: Message,
    #[child]
    avatar: MessageAvatar,
    #[child]
    face: Rect,
    #[child]
    content: MessageContent,
    #[child]
    header: MessageHeader,
    #[child]
    name: Text,
    #[child]
    plain: Rect,
    #[child]
    tagged: Rect,
    #[child]
    footer: MessageFooter,
    #[child]
    time: Text,
}
fn setup(s: &mut Scene, c: &mut BuildContext, props: MessageProps<'_>) {
    c.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let theme = Theme::default();
    s.root.width(px(360.)).height(px(300.));
    theme.provide_text_style(c, s.root.id()).unwrap();
    s.message.configure(c, &theme, props).unwrap();
    s.avatar.configure(c, &theme).unwrap();
    s.content.configure(c, &theme).unwrap();
    s.header.configure(c, &theme).unwrap();
    s.footer.configure(c, &theme).unwrap();
    s.face.width(px(32.)).height(px(32.));
    s.name.text("Ada".to_owned());
    s.time.text("12:30".to_owned());
    s.plain.width(px(40.)).height(px(18.));
    s.tagged
        .width(px(40.))
        .height(px(18.))
        .align_self(Some(align_start()));
    s.avatar.automation_id("avatar");
    s.message.automation_id("message");
}
#[test]
fn all_six_parts_are_independent_empty_containers_and_never_invent_content() {
    with_build_context(|c| {
        let theme = Theme::default();
        macro_rules! empty {
            ($ty:ty) => {
                let mut part = <$ty>::build(c).unwrap();
                part.configure(c, &theme).unwrap();
                assert_eq!(c.tree.node(part.id()).unwrap().child_ids().count(), 0);
            };
        }
        empty!(MessageGroup);
        empty!(MessageAvatar);
        empty!(MessageContent);
        empty!(MessageHeader);
        empty!(MessageFooter);
        let mut message = Message::build(c).unwrap();
        message
            .configure(c, &theme, MessageProps::default())
            .unwrap();
        assert_eq!(c.tree.node(message.id()).unwrap().child_ids().count(), 0);
    });
}
#[test]
fn live_align_and_author_data_selectors_reverse_the_row_without_remounting_parts() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let align = StateCell::new(MessageAlign::Start);
        setup(
            &mut s,
            c,
            MessageProps {
                align_source: Some(&align),
                ..Default::default()
            },
        );
        let ids = (
            s.message.id(),
            s.avatar.id(),
            s.content.id(),
            s.header.id(),
            s.footer.id(),
        );
        for value in [MessageAlign::End, MessageAlign::Start, MessageAlign::End] {
            align.set(value);
            settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
            assert_eq!(
                c.tree.node(s.message.id()).unwrap().style().flex_direction,
                if value == MessageAlign::End {
                    gfx_ui::lib::taffy::FlexDirection::RowReverse
                } else {
                    flex_row()
                }
            );
            assert_eq!(
                ids,
                (
                    s.message.id(),
                    s.avatar.id(),
                    s.content.id(),
                    s.header.id(),
                    s.footer.id()
                )
            );
        }
        let attrs = State::new(Attributes::default().with("align", "start"));
        let alias = Provider::new(c, s.message.as_ref()).unwrap();
        alias.bind(c, &attrs).unwrap();
        settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        assert_eq!(
            c.tree.node(s.message.id()).unwrap().style().flex_direction,
            flex_row()
        );
    });
}
#[test]
fn footer_presence_moves_the_whole_avatar_without_reserving_extra_layout_height() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        setup(&mut s, c, MessageProps::default());
        let before = settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        let attrs = State::new(Attributes::default().with("slot", "custom-footer"));
        let alias = Provider::new(c, s.footer.as_ref()).unwrap();
        alias.bind(c, &attrs).unwrap();
        let after = settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        let b = before
            .unique_node_by_automation_id("avatar")
            .unwrap()
            .bounds;
        let a = after.unique_node_by_automation_id("avatar").unwrap().bounds;
        assert_eq!(a.y - b.y, 32.);
        assert_eq!(
            before
                .unique_node_by_automation_id("message")
                .unwrap()
                .bounds,
            after
                .unique_node_by_automation_id("message")
                .unwrap()
                .bounds
        );
    });
}
#[test]
fn any_ghost_descendant_removes_only_header_and_footer_horizontal_padding() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        setup(&mut s, c, MessageProps::default());
        let attrs = State::new(Attributes::default());
        let alias = Provider::new(c, s.tagged.as_ref()).unwrap();
        alias.bind(c, &attrs).unwrap();
        for ghost in [false, true, false] {
            attrs.set(if ghost {
                Attributes::default().with("variant", "ghost")
            } else {
                Attributes::default()
            });
            settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
            for id in [s.header.id(), s.footer.id()] {
                let style = c.tree.node(id).unwrap().style();
                let expected =
                    gfx_ui::lib::taffy::LengthPercentage::length(if ghost { 0. } else { 12. });
                assert_eq!(style.padding.left, expected);
                assert_eq!(style.padding.right, expected);
            }
        }
    });
}
#[test]
fn an_end_message_aligns_only_immediate_data_slot_children_and_restores_latest_authored_alignment()
{
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let align = StateCell::new(MessageAlign::End);
        setup(
            &mut s,
            c,
            MessageProps {
                align_source: Some(&align),
                ..Default::default()
            },
        );
        let attrs = State::new(Attributes::default().with("slot", "custom"));
        let alias = Provider::new(c, s.tagged.as_ref()).unwrap();
        alias.bind(c, &attrs).unwrap();
        settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        assert_eq!(
            c.tree.node(s.tagged.id()).unwrap().style().align_self,
            Some(align_end())
        );
        assert_eq!(c.tree.node(s.plain.id()).unwrap().style().align_self, None);
        s.tagged.align_self(Some(align_stretch()));
        settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        assert_eq!(
            c.tree.node(s.tagged.id()).unwrap().style().align_self,
            Some(align_end())
        );
        align.set(MessageAlign::Start);
        settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        assert_eq!(
            c.tree.node(s.tagged.id()).unwrap().style().align_self,
            Some(align_stretch())
        );
    });
}
#[test]
fn reconfiguration_retires_the_old_alignment_source() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let old = StateCell::new(MessageAlign::End);
        setup(
            &mut s,
            c,
            MessageProps {
                align_source: Some(&old),
                ..Default::default()
            },
        );
        s.message
            .configure(c, &Theme::default(), MessageProps::default())
            .unwrap();
        old.set(MessageAlign::Start);
        old.set(MessageAlign::End);
        settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
        assert_eq!(
            c.tree.node(s.message.id()).unwrap().style().flex_direction,
            flex_row()
        );
    });
}
#[component(hierarchy:outer {marker owner {surface {inner {content {footer}}}}})]
struct Nested {
    #[child]
    outer: Message,
    #[child]
    marker: Rect,
    #[child]
    owner: Rect,
    #[child]
    surface: Rect,
    #[child]
    inner: Message,
    #[child]
    content: MessageContent,
    #[child]
    footer: MessageFooter,
}
#[test]
fn nested_start_messages_inherit_outer_end_and_ghost_only_in_the_same_physical_tree() {
    with_build_context(|ctx| {
        let mut s = Nested::build(ctx).unwrap();
        let theme = Theme::default();
        s.outer
            .configure(
                ctx,
                &theme,
                MessageProps {
                    align: MessageAlign::End,
                    ..Default::default()
                },
            )
            .unwrap();
        s.inner
            .configure(ctx, &theme, MessageProps::default())
            .unwrap();
        s.content.configure(ctx, &theme).unwrap();
        s.footer.configure(ctx, &theme).unwrap();
        let ghost = Provider::new(ctx, s.marker.as_ref()).unwrap();
        ghost
            .bind(
                ctx,
                &State::new(Attributes::default().with("variant", "ghost")),
            )
            .unwrap();
        for separated in [false, true, false] {
            let _boundary = separated.then(|| {
                data::source::Portal::new(ctx, s.owner.as_ref(), s.surface.as_ref()).unwrap()
            });
            settled_semantic_snapshot(s.as_mut(), ctx, (360., 300.)).unwrap();
            assert_eq!(
                ctx.tree.node(s.inner.id()).unwrap().style().flex_direction,
                flex_row()
            );
            let footer = ctx.tree.node(s.footer.id()).unwrap();
            assert_eq!(
                footer.style().justify_content == gfx_ui::lib::taffy::JustifyContent::FLEX_END,
                !separated
            );
            assert_eq!(
                footer.style().padding.left,
                gfx_ui::lib::taffy::LengthPercentage::length(if separated { 12. } else { 0. })
            );
            assert_eq!(footer.style().align_self == Some(align_end()), !separated);
        }
    });
}

#[component(hierarchy:message {avatar {face} header owner {surface {footer}}})]
struct FooterPortal {
    #[child]
    message: Message,
    #[child]
    avatar: MessageAvatar,
    #[child]
    face: Rect,
    #[child]
    header: MessageHeader,
    #[child]
    owner: Rect,
    #[child]
    surface: Rect,
    #[child]
    footer: MessageFooter,
}

#[test]
fn a_portaled_footer_and_ghost_variant_do_not_restyle_the_host_message() {
    with_build_context(|ctx| {
        let mut s = FooterPortal::build(ctx).unwrap();
        let theme = Theme::default();
        s.message
            .configure(ctx, &theme, MessageProps::default())
            .unwrap();
        s.message.height(px(120.));
        s.avatar.configure(ctx, &theme).unwrap();
        s.avatar.automation_id("avatar");
        s.face.width(px(32.)).height(px(32.));
        s.header.configure(ctx, &theme).unwrap();
        s.footer.configure(ctx, &theme).unwrap();
        let ghost = Provider::new(ctx, s.footer.as_ref()).unwrap();
        ghost
            .bind(
                ctx,
                &State::new(Attributes::default().with("variant", "ghost")),
            )
            .unwrap();
        for separated in [true, false, true] {
            let _boundary = separated.then(|| {
                data::source::Portal::new(ctx, s.owner.as_ref(), s.surface.as_ref()).unwrap()
            });
            let frame = settled_semantic_snapshot(s.as_mut(), ctx, (360., 120.)).unwrap();
            let avatar = frame.unique_node_by_automation_id("avatar").unwrap();
            assert_eq!(avatar.bounds.y, if separated { 88. } else { 56. });
            assert_eq!(
                ctx.tree.node(s.header.id()).unwrap().style().padding.left,
                gfx_ui::lib::taffy::LengthPercentage::length(if separated { 12. } else { 0. })
            );
        }
    });
}

#[component(hierarchy:root {content {header bubble footer}})]
struct BubbleMessage {
    #[child]
    root: Message,
    #[child]
    content: MessageContent,
    #[child]
    header: MessageHeader,
    #[child]
    bubble: crate::bubble::Bubble,
    #[child]
    footer: MessageFooter,
}
#[test]
fn a_real_bubble_ghost_variant_drives_message_group_selectors() {
    with_build_context(|c| {
        let mut s = BubbleMessage::build(c).unwrap();
        let theme = Theme::default();
        s.root
            .configure(c, &theme, MessageProps::default())
            .unwrap();
        s.content.configure(c, &theme).unwrap();
        s.header.configure(c, &theme).unwrap();
        s.footer.configure(c, &theme).unwrap();
        let variant = StateCell::new(crate::bubble::BubbleVariant::Default);
        s.bubble
            .configure(
                c,
                crate::bubble::BubbleProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        for ghost in [true, false, true] {
            variant.set(if ghost {
                crate::bubble::BubbleVariant::Ghost
            } else {
                crate::bubble::BubbleVariant::Default
            });
            settled_semantic_snapshot(s.as_mut(), c, (360., 300.)).unwrap();
            assert_eq!(
                c.tree.node(s.header.id()).unwrap().style().padding.left,
                gfx_ui::lib::taffy::LengthPercentage::length(if ghost { 0. } else { 12. })
            );
        }
    });
}
