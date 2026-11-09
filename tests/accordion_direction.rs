//! Pinned Accordion Root declares DOM layout direction independently of context-only Provider.
use gfx_ui_shadcn::{
    accordion::{Accordion, AccordionEvents, AccordionState},
    direction::{Direction, DirectionProvider, use_direction},
    gfx_ui::{
        build::Widget, elements::Rect, macros::component, testing::with_build_context,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider, use_layout_direction},
};
#[component(hierarchy:root {accordion {child} sibling})]
struct ContextTree {
    #[child]
    root: DirectionProvider<Rect>,
    #[child]
    accordion: Accordion,
    #[child]
    child: Rect,
    #[child]
    sibling: Rect,
}
#[component(hierarchy:root {accordion {child}})]
struct LayoutTree {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    accordion: Accordion,
    #[child]
    child: Rect,
}
#[test]
fn root_declares_live_context_direction_without_changing_siblings_or_native_topology() {
    with_build_context(|ctx| {
        let mut tree = ContextTree::build(ctx).unwrap();
        let source = StateCell::new(Direction::Rtl);
        tree.root.configure(ctx, Some(&source)).unwrap();
        tree.accordion
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let root = use_layout_direction(ctx, tree.accordion.root.as_ref()).unwrap();
        let child = use_layout_direction(ctx, tree.child.as_ref()).unwrap();
        let sibling = use_layout_direction(ctx, tree.sibling.as_ref()).unwrap();
        let behavior = use_direction(ctx, tree.child.as_ref()).unwrap();
        let generation = ctx.tree.structure_generation();
        let children: Vec<_> = ctx
            .tree
            .node(tree.accordion.id())
            .unwrap()
            .child_ids()
            .collect();
        assert_eq!(root.source().get_val(), Some(LayoutDirection::Rtl));
        assert_eq!(child.source().get_val(), Some(LayoutDirection::Rtl));
        assert_eq!(
            sibling.source().get_val(),
            None,
            "DirectionProvider does not declare CSS direction"
        );
        assert_eq!(behavior.source().get_val(), Direction::Rtl);
        source.set(Direction::Ltr);
        assert_eq!(root.source().get_val(), Some(LayoutDirection::Ltr));
        assert_eq!(child.source().get_val(), Some(LayoutDirection::Ltr));
        assert_eq!(ctx.tree.structure_generation(), generation);
        assert_eq!(
            ctx.tree
                .node(tree.accordion.id())
                .unwrap()
                .child_ids()
                .collect::<Vec<_>>(),
            children
        );
    });
}
#[test]
fn default_context_direction_resets_an_opposite_ancestor_css_declaration() {
    with_build_context(|ctx| {
        let mut tree = LayoutTree::build(ctx).unwrap();
        tree.root.configure(ctx, LayoutDirection::Rtl).unwrap();
        tree.accordion
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let layout = use_layout_direction(ctx, tree.child.as_ref()).unwrap();
        let behavior = use_direction(ctx, tree.child.as_ref()).unwrap();
        assert_eq!(
            layout.source().get_val(),
            Some(LayoutDirection::Ltr),
            "the source Root authors dir=ltr from default useDirection, overriding inherited CSS rtl"
        );
        assert_eq!(behavior.source().get_val(), Direction::Ltr);
    });
}

#[test]
fn live_root_override_changes_layout_but_never_replaces_base_direction_context() {
    with_build_context(|ctx| {
        let mut tree = ContextTree::build(ctx).unwrap();
        let context = StateCell::new(Direction::Rtl);
        tree.root.configure(ctx, Some(&context)).unwrap();
        let state = AccordionState::default();
        tree.accordion
            .configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let layout = use_layout_direction(ctx, tree.child.as_ref()).unwrap();
        let behavior = use_direction(ctx, tree.child.as_ref()).unwrap();
        state.dir.set(Some(LayoutDirection::Ltr));
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Ltr));
        assert_eq!(behavior.source().get_val(), Direction::Rtl);
        context.set(Direction::Ltr);
        state.dir.set(Some(LayoutDirection::Rtl));
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Rtl));
        assert_eq!(behavior.source().get_val(), Direction::Ltr);
        state.dir.set(None);
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Ltr));
    });
}
#[test]
fn root_reconfiguration_releases_the_previous_override_without_replacing_the_root() {
    with_build_context(|ctx| {
        let mut tree = ContextTree::build(ctx).unwrap();
        tree.root
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        let old = AccordionState::default();
        old.dir.set(Some(LayoutDirection::Ltr));
        tree.accordion
            .configure(ctx, &old, AccordionEvents::default())
            .unwrap();
        let layout = use_layout_direction(ctx, tree.child.as_ref()).unwrap();
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Ltr));
        let id = tree.accordion.id();
        let generation = ctx.tree.structure_generation();
        let current = AccordionState::default();
        tree.accordion
            .configure(ctx, &current, AccordionEvents::default())
            .unwrap();
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Rtl));
        old.dir.set(Some(LayoutDirection::Rtl));
        old.dir.set(Some(LayoutDirection::Ltr));
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Rtl));
        assert_eq!(tree.accordion.id(), id);
        assert_eq!(ctx.tree.structure_generation(), generation);
    });
}
#[test]
fn root_direction_preserves_authored_parent_alignment_and_supplies_a_logical_default() {
    use gfx_ui_shadcn::gfx_ui::{
        text::{TextAlign, TextAlignDirection, TextStyle, TextStyleScope},
        var::State,
    };
    with_build_context(|ctx| {
        let mut tree = ContextTree::build(ctx).unwrap();
        let authored = State::new(TextStyle {
            align: Some(TextAlign::Center),
            ..Default::default()
        });
        ctx.provide_text_style(tree.root.id(), &authored).unwrap();
        tree.root
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        tree.accordion
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let reading = ctx
            .text_style_reader(tree.child.id(), TextStyleScope::Ancestors)
            .unwrap();
        assert_eq!(reading.source().get_ref().align, Some(TextAlign::Center));
        assert_eq!(
            reading.source().get_ref().align_direction,
            Some(TextAlignDirection::Rtl)
        );
        authored.set(TextStyle::default());
        tree.accordion.before_compute_layout(ctx, true).unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.source().get_ref().align, Some(TextAlign::Start));
        assert_eq!(
            reading.source().get_ref().align_direction,
            Some(TextAlignDirection::Rtl)
        );
    });
}
#[component(hierarchy:root {left {accordion {child}} right})]
struct MovingTree {
    #[child]
    root: Rect,
    #[child]
    left: DirectionProvider<Rect>,
    #[child]
    accordion: Accordion,
    #[child]
    child: Rect,
    #[child]
    right: DirectionProvider<Rect>,
}
#[test]
fn root_preparation_follows_a_new_context_parent_without_reconstructing_its_children() {
    with_build_context(|ctx| {
        let mut tree = MovingTree::build(ctx).unwrap();
        tree.left
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        tree.right.configure(ctx, None).unwrap();
        tree.accordion
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let layout = use_layout_direction(ctx, tree.child.as_ref()).unwrap();
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Rtl));
        let id = tree.accordion.id();
        ctx.tree.set_children(tree.right.id(), &[id]).unwrap();
        tree.accordion.before_compute_layout(ctx, true).unwrap();
        assert_eq!(layout.source().get_val(), Some(LayoutDirection::Ltr));
        assert_eq!(tree.accordion.id(), id);
        assert_eq!(ctx.tree.parent(tree.child.id()).unwrap(), Some(id));
    });
}

#[test]
fn custom_trigger_content_inherits_its_own_text_recipe_and_physical_left_alignment() {
    use gfx_ui_shadcn::{
        accordion::{
            AccordionItem, AccordionItemEvents, AccordionItemProps, AccordionTrigger,
            AccordionTriggerProps,
        },
        gfx_ui::{
            elements::Text,
            text::{TextAlign, TextAlignDirection, TextStyle, TextStyleScope, TextWeight},
        },
        theme::Theme,
    };
    with_build_context(|ctx| {
        let mut tree = ContextTree::build(ctx).unwrap();
        ctx.provide_text_style(
            tree.root.id(),
            TextStyle {
                font_size: Some(26.0),
                weight: Some(TextWeight::NORMAL),
                align: Some(TextAlign::Right),
                ..Default::default()
            },
        )
        .unwrap();
        tree.root
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        tree.accordion
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let theme = Theme::default();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &tree.accordion.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        let mut trigger = AccordionTrigger::build(ctx).unwrap();
        trigger
            .configure(
                ctx,
                &theme,
                &item.context(),
                AccordionTriggerProps {
                    accessible_name: Some("Custom heading"),
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let text = Text::build(ctx).unwrap();
        ctx.add_child(tree.accordion.id(), item.id()).unwrap();
        ctx.add_child(item.id(), trigger.id()).unwrap();
        ctx.add_child(trigger.content_mut().id(), text.id())
            .unwrap();
        tree.accordion.before_compute_layout(ctx, true).unwrap();
        trigger.before_compute_layout(ctx, true).unwrap();
        let reading = ctx
            .text_style_reader(text.id(), TextStyleScope::Ancestors)
            .unwrap();
        let style = reading.source();
        assert_eq!(
            style.get_ref().font_size,
            Some(14.0),
            "custom content skipped text-sm"
        );
        assert_eq!(style.get_ref().line_height, Some(20.0.into()));
        assert_eq!(style.get_ref().weight, Some(TextWeight::MEDIUM));
        assert_eq!(
            style.get_ref().align,
            Some(TextAlign::Left),
            "source text-left is physical even in RTL"
        );
        assert_eq!(
            style.get_ref().align_direction,
            Some(TextAlignDirection::Rtl)
        );
    });
}

#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::accordion::{
    AccordionContent, AccordionContentProps, AccordionItem, AccordionItemEvents, AccordionItemProps,
};
#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {accordion {item {content}}})]
struct ContentDirectionTree {
    #[child]
    root: DirectionProvider<Rect>,
    #[child]
    accordion: Accordion,
    #[child]
    item: AccordionItem,
    #[child]
    content: AccordionContent,
}
#[test]
fn neutral_panel_body_hosts_follow_inline_direction_without_remounting_the_body() {
    panel_inline_flow(None);
}
#[test]
fn a_panel_factorys_explicit_ltr_declaration_wins_over_inherited_rtl() {
    panel_inline_flow(Some(LayoutDirection::Ltr));
}
#[test]
fn a_panel_factorys_explicit_rtl_declaration_survives_context_changes() {
    panel_inline_flow(Some(LayoutDirection::Rtl));
}
fn panel_inline_flow(explicit: Option<LayoutDirection>) {
    use gfx_ui_shadcn::{
        gfx_ui::{elements::DynChildren, layout::StyleExt, motion::MotionPolicy, prelude::*},
        theme::Theme,
    };
    with_build_context(|ctx| {
        let mut tree = ContentDirectionTree::build(ctx).unwrap();
        let direction = StateCell::new(Direction::Rtl);
        tree.root.configure(ctx, Some(&direction)).unwrap();
        tree.root.width(px(400.0)).height(px(300.0));
        let state = AccordionState::new(vec!["one".into()]);
        tree.accordion
            .configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        tree.item
            .configure(
                ctx,
                &theme,
                &tree.accordion.context(),
                AccordionItemProps {
                    value: Some("one"),
                    ..Default::default()
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
        tree.content
            .configure::<DynChildren, _>(
                ctx,
                &theme,
                &tree.item.context(),
                AccordionContentProps::default(),
                move |body, _| {
                    if let Some(direction) = explicit {
                        body.layout_direction(direction);
                    }
                    body.display(flex())
                        .flex_direction(flex_row())
                        .width(pct(100.0))
                        .gap(px(8.0));
                    for name in ["direction-alpha", "direction-beta"] {
                        body.handle()
                            .push_with::<Rect, _>(move |rect, _| {
                                rect.width(px(72.0)).height(px(24.0)).automation_id(name);
                                Ok(())
                            })
                            .unwrap();
                    }
                    Ok(())
                },
            )
            .unwrap();
        let first = frames::idle(tree.as_mut(), ctx, (400.0, 300.0)).unwrap();
        let a = first
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("direction-alpha"))
            .unwrap();
        let b = first
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("direction-beta"))
            .unwrap();
        assert!(
            (a.bounds.x > b.bounds.x) == (explicit != Some(LayoutDirection::Ltr)),
            "Panel body ignored inherited direction or its caller-authored override"
        );
        let ids = (a.id, b.id);
        direction.set(Direction::Ltr);
        let next = frames::idle(tree.as_mut(), ctx, (400.0, 300.0)).unwrap();
        let a = next
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("direction-alpha"))
            .unwrap();
        let b = next
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("direction-beta"))
            .unwrap();
        assert_eq!(
            a.bounds.x > b.bounds.x,
            explicit == Some(LayoutDirection::Rtl)
        );
        assert_eq!(
            (a.id, b.id),
            ids,
            "direction changes remounted caller content"
        );
    });
}
