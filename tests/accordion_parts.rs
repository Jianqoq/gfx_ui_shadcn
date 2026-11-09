use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionEvents, AccordionItem, AccordionItemEvents, AccordionItemProps,
        AccordionState, AccordionTrigger, AccordionTriggerProps,
    },
    gfx_ui::{
        build::Widget,
        hit_test::result::BoxHitTestResult,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    theme::Theme,
};

#[test]
fn trigger_uses_a_level_three_heading_and_a_focusable_aria_disabled_button() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("one"),
                ..Default::default()
            },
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
                    label: "First heading",
                    ..Default::default()
                },
            )
            .unwrap();
        let id = trigger.control_id();
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Heading && node.heading_level == Some(3))
        );
        let button = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::Button)
            .unwrap();
        assert!(button.focusable && button.invokable && !button.disabled);
        assert_eq!(button.expanded, Some(false));
        state.value.set(vec!["one".into()]);
        state.disabled.set(true);
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        let button = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::Button)
            .unwrap();
        assert!(button.focusable && button.disabled && !button.invokable && !button.clickable);
        assert_eq!(button.expanded, Some(true));
        assert_eq!(
            trigger.control_id(),
            id,
            "state changes remounted the Trigger"
        );
        let mut hit = BoxHitTestResult::new();
        assert!(!trigger.hit_test(&mut hit, (20.0, 20.0), None).unwrap());
        assert!(
            hit.is_empty(),
            "disabled Trigger descendants still received pointer input"
        );
    });
}

#[test]
fn trigger_replacement_retires_old_disabled_and_item_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut a: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let mut b: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        a.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("a"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        b.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("b"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let disabled = StateCell::new(false);
        let mut trigger = AccordionTrigger::build(ctx).unwrap();
        trigger
            .configure(
                ctx,
                &theme,
                &a.context(),
                AccordionTriggerProps {
                    label: "A",
                    disabled: Some(&disabled),
                    ..Default::default()
                },
            )
            .unwrap();
        trigger
            .configure(
                ctx,
                &theme,
                &b.context(),
                AccordionTriggerProps {
                    label: "B",
                    ..Default::default()
                },
            )
            .unwrap();
        disabled.set(true);
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        let button = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(button.name.as_deref(), Some("B"));
        assert!(!button.disabled);
        a.context().request_open(true).unwrap();
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Button)
                .unwrap()
                .expanded,
            Some(false)
        );
        b.context().request_open(true).unwrap();
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Button)
                .unwrap()
                .expanded,
            Some(true)
        );
    });
}

#[test]
fn item_does_not_override_a_typed_childs_authored_layout_mode() {
    use gfx_ui_shadcn::{
        button::{Button, ButtonEvents, ButtonProps},
        gfx_ui::lib::taffy::Display,
    };
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem<Button>> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        item.content
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Typed child",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        semantic_snapshot(&mut *item, ctx, (400.0, 300.0)).unwrap();
        assert_eq!(
            ctx.tree.taffy_style(item.content.id()).unwrap().display,
            Display::Flex,
            "Item changed a composed control's authored display mode"
        );
    });
}

#[test]
fn trigger_rejects_a_foreign_window_before_replacing_its_working_configuration() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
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
                    label: "Original",
                    ..Default::default()
                },
            )
            .unwrap();
        with_build_context(|other| {
            let mut foreign_root = Accordion::build(other).unwrap();
            foreign_root
                .configure(
                    other,
                    &AccordionState::default(),
                    AccordionEvents::default(),
                )
                .unwrap();
            let mut foreign: Box<AccordionItem> = AccordionItem::build(other).unwrap();
            foreign
                .configure(
                    other,
                    &theme,
                    &foreign_root.context(),
                    AccordionItemProps::default(),
                    AccordionItemEvents::default(),
                )
                .unwrap();
            assert!(
                trigger
                    .configure(
                        other,
                        &theme,
                        &foreign.context(),
                        AccordionTriggerProps {
                            label: "Foreign",
                            ..Default::default()
                        }
                    )
                    .is_err(),
                "Trigger accepted hooks and metadata from another window"
            );
        });
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Button
                    && node.name.as_deref() == Some("Original"))
        );
    });
}

#[test]
fn style_and_item_root_changes_retarget_existing_trigger_without_remounting() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut a = Accordion::build(ctx).unwrap();
        let first = AccordionState::default();
        a.configure(ctx, &first, AccordionEvents::default())
            .unwrap();
        let mut b = Accordion::build(ctx).unwrap();
        let second = AccordionState::default();
        b.configure(ctx, &second, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &a.context(),
            AccordionItemProps {
                value: Some("one"),
                ..Default::default()
            },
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
                    label: "Retained",
                    ..Default::default()
                },
            )
            .unwrap();
        let id = trigger.control_id();
        // This headless fixture is itself the layout root, so author its inline size explicitly.
        // Real Item composition stretches the Header through the enclosing block/flex parent.
        use gfx_ui_shadcn::gfx_ui::{layout::StyleExt, prelude::px};
        trigger.header_mut().width(px(400.0));
        for (style, height) in [
            (gfx_ui_shadcn::style::Style::Nova, 42.0),
            (gfx_ui_shadcn::style::Style::Vega, 54.0),
        ] {
            theme.style.set(style);
            let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Button)
                .unwrap();
            assert_eq!(node.bounds.height, height);
            assert_eq!(node.bounds.width, 400.0);
            assert_eq!(trigger.control_id(), id);
        }
        item.configure(
            ctx,
            &theme,
            &b.context(),
            AccordionItemProps {
                value: Some("two"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        first.value.set(vec!["one".into()]);
        first.disabled.set(true);
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(node.expanded, Some(false));
        assert!(!node.disabled);
        second.value.set(vec!["two".into()]);
        let snapshot = semantic_snapshot(&mut *trigger, ctx, (400.0, 300.0)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Button)
                .unwrap()
                .expanded,
            Some(true)
        );
    });
}

#[test]
fn actual_trigger_removal_cannot_be_reconfigured_and_revive_retired_bindings() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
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
                    label: "Retired",
                    ..Default::default()
                },
            )
            .unwrap();
        trigger.drop_widget(ctx).unwrap();
        assert!(
            trigger
                .configure(
                    ctx,
                    &theme,
                    &item.context(),
                    AccordionTriggerProps {
                        label: "Revived",
                        ..Default::default()
                    }
                )
                .is_err()
        );
    });
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {trigger ordinary})]
struct PositionedTriggerStack {
    #[child]
    root: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    ordinary: gfx_ui_shadcn::gfx_ui::elements::Rect,
}

#[test]
fn positioned_trigger_paints_and_hits_above_a_later_overlapping_flow_sibling() {
    use gfx_ui_shadcn::gfx_ui::{
        input::MouseButton, layout::StyleExt, lib::taffy::Display, prelude::px,
        testing::settled_semantic_snapshot,
    };
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut item =
            AccordionItem::<gfx_ui_shadcn::gfx_ui::elements::DynChildren>::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        let mut stack = PositionedTriggerStack::build(ctx).unwrap();
        stack
            .root
            .display(Display::Block)
            .width(px(400.))
            .height(px(120.));
        stack
            .trigger
            .configure(
                ctx,
                &theme,
                &item.context(),
                AccordionTriggerProps {
                    label: "Positioned trigger",
                    ..Default::default()
                },
            )
            .unwrap();
        stack.trigger.header_mut().width(px(400.));
        stack
            .ordinary
            .width(px(400.))
            .height(px(42.))
            .margin_top(px(-42.));
        stack
            .ordinary
            .on_mouse_down(ctx, MouseButton::Left, |_| Ok(()));
        settled_semantic_snapshot(stack.as_mut(), ctx, (400., 120.)).unwrap();
        let mut hits = BoxHitTestResult::new();
        assert!(stack.hit_test(&mut hits, (20., 20.), None).unwrap());
        let press_owner = hits
            .entries()
            .iter()
            .find(|hit| {
                hit.target == stack.trigger.control_id() || hit.target == stack.ordinary.id()
            })
            .unwrap()
            .target;
        assert_eq!(
            press_owner,
            stack.trigger.control_id(),
            "source relative Trigger was covered by a later ordinary flow sibling"
        );
        // Leaf text may precede its button in the physical hit path. Compare actual press
        // owners, and verify an explicit caller static-order override restores ordinary flow.
        stack.trigger.header_mut().paint_layer(0);
        settled_semantic_snapshot(stack.as_mut(), ctx, (400., 120.)).unwrap();
        let mut ordinary = BoxHitTestResult::new();
        stack.hit_test(&mut ordinary, (20., 20.), None).unwrap();
        assert_eq!(
            ordinary.entries().first().unwrap().target,
            stack.ordinary.id()
        );
    });
}
