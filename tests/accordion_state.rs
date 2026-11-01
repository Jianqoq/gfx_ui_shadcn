//! Native Item indices follow connected tree order, not registration order or Item values.
use gfx_ui_shadcn::{
    accordion::*,
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};
fn frame(root: &mut Accordion, ctx: &mut BuildContext) {
    for _ in 0..3 {
        settled_semantic_snapshot(root, ctx, (480.0, 360.0)).unwrap();
    }
}
#[test]
fn item_indices_follow_native_order_include_disabled_and_ignore_plain_siblings() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::new(vec!["a".into()]);
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut items = Vec::new();
        // Configure in reverse order, then insert in authored order.
        for name in ["c", "b", "a"] {
            let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
            item.configure(
                ctx,
                &Theme::default(),
                &root.context(),
                AccordionItemProps {
                    value: Some(name),
                    disabled: Some(&StateCell::new(name == "b")),
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
            assert_eq!(item.context().index().unwrap(), -1);
            items.push(item);
        }
        let contexts = items
            .iter()
            .rev()
            .map(|item| item.context())
            .collect::<Vec<_>>();
        // A static layout parent may contain arbitrary caller-authored nodes.
        for item in &items {
            ctx.tree.add_child(root.id(), item.id()).unwrap();
        }
        ctx.tree
            .set_children(root.id(), &[items[2].id(), items[1].id(), items[0].id()])
            .unwrap();
        // Static children are not walked by DynChildren; drive each actual Item's preparation.
        for item in &mut items {
            item.before_compute_layout(ctx, true).unwrap();
        }
        assert_eq!(
            contexts
                .iter()
                .map(|c| c.index().unwrap())
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        let spacer = Rect::build(ctx).unwrap();
        ctx.tree
            .set_children(
                root.id(),
                &[items[0].id(), spacer.id(), items[2].id(), items[1].id()],
            )
            .unwrap();
        for item in &mut items {
            item.before_compute_layout(ctx, true).unwrap();
        }
        assert_eq!(
            contexts
                .iter()
                .map(|c| c.index().unwrap())
                .collect::<Vec<_>>(),
            [1, 2, 0]
        );
        assert!(contexts[1].is_disabled().unwrap());
        assert_eq!(contexts[0].value().unwrap(), "a");
    });
}
#[test]
fn dynamic_reorder_and_removal_preserve_identity_and_publish_new_indices() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let contexts = Rc::new(RefCell::new(Vec::new()));
        let mut ids = Vec::new();
        for name in ["a", "b", "c"] {
            let owner = root.context();
            let output = contexts.clone();
            ids.push(
                root.root
                    .handle()
                    .push_with::<AccordionItem, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &Theme::default(),
                            &owner,
                            AccordionItemProps {
                                value: Some(name),
                                ..Default::default()
                            },
                            AccordionItemEvents::default(),
                        )?;
                        output.borrow_mut().push(item.context());
                        Ok(())
                    })
                    .unwrap()
                    .0,
            );
        }
        frame(&mut root, ctx);
        let contexts = contexts.borrow();
        assert_eq!(
            contexts
                .iter()
                .map(|c| c.index().unwrap())
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        root.root.handle().move_child(ids[2], 0).unwrap();
        frame(&mut root, ctx);
        assert_eq!(
            contexts
                .iter()
                .map(|c| c.index().unwrap())
                .collect::<Vec<_>>(),
            [1, 2, 0]
        );
        root.root.handle().remove(ids[1]).unwrap();
        frame(&mut root, ctx);
        assert!(contexts[1].index().is_err());
        assert_eq!(contexts[0].index().unwrap(), 1);
        assert_eq!(contexts[2].index().unwrap(), 0);
    });
}
#[test]
fn item_view_state_tracks_root_orientation_selection_and_own_disability() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::new(vec!["entry".into()]);
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let disabled = StateCell::new(false);
        item.configure(
            ctx,
            &Theme::default(),
            &root.context(),
            AccordionItemProps {
                value: Some("entry"),
                disabled: Some(&disabled),
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let visual = item.context().view_state().unwrap();
        assert!(visual.get_val().open);
        assert!(!visual.get_val().hidden);
        assert_eq!(visual.get_val().orientation, AccordionOrientation::Vertical);
        state.orientation.set(AccordionOrientation::Horizontal);
        assert_eq!(
            visual.get_val().orientation,
            AccordionOrientation::Horizontal
        );
        disabled.set(true);
        assert!(visual.get_val().disabled);
        disabled.set(false);
        state.disabled.set(true);
        assert!(visual.get_val().disabled);
        state.value.set(vec![]);
        assert!(!visual.get_val().open);
        // Without a Panel completion, the source Collapsible retains its mounted flag.
        assert!(!visual.get_val().hidden);
        let snapshot = item.context().snapshot().unwrap();
        assert!(snapshot.value.is_empty());
        assert_eq!(snapshot.state, visual.get_val());
    });
}

#[test]
fn reconfiguring_a_value_keeps_its_index_lease_and_rebinding_changes_only_its_group() {
    with_build_context(|ctx| {
        let mut a = Accordion::build(ctx).unwrap();
        let mut b = Accordion::build(ctx).unwrap();
        a.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        b.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut row: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let mut sibling: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let theme = Theme::default();
        for item in [&mut row, &mut sibling] {
            item.configure(
                ctx,
                &theme,
                &a.context(),
                AccordionItemProps::default(),
                AccordionItemEvents::default(),
            )
            .unwrap();
            ctx.tree.add_child(a.id(), item.id()).unwrap();
        }
        row.before_compute_layout(ctx, true).unwrap();
        sibling.before_compute_layout(ctx, true).unwrap();
        let fallback = row.context().value().unwrap();
        let source = row.context().view_state().unwrap();
        let changes = Rc::new(RefCell::new(Vec::new()));
        let output = changes.clone();
        let _watch = source.watch(move |state| output.borrow_mut().push(state.index));
        row.configure(
            ctx,
            &theme,
            &a.context(),
            AccordionItemProps {
                value: Some("new value"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        assert_eq!(row.context().index().unwrap(), 0);
        assert!(!changes.borrow().contains(&-1));
        row.configure(
            ctx,
            &theme,
            &b.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        sibling.before_compute_layout(ctx, true).unwrap();
        row.before_compute_layout(ctx, true).unwrap();
        assert_eq!(sibling.context().index().unwrap(), 0);
        assert_eq!(row.context().index().unwrap(), 0);
        assert_eq!(row.context().value().unwrap(), fallback);
        assert!(row.context().snapshot().unwrap().value.is_empty());
    });
}
#[test]
fn native_item_frame_status_settles_independently_of_a_missing_panel() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &Theme::default(),
            &root.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let flags = item.context().view_state().unwrap();
        assert_eq!(flags.get_val().transition_status, None);
        state.value.set(vec!["entry".into()]);
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Starting)
        );
        settled_semantic_snapshot(&mut *item, ctx, (480.0, 360.0)).unwrap();
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Idle)
        );
        state.value.set(vec![]);
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Idle)
        );
        settled_semantic_snapshot(&mut *item, ctx, (480.0, 360.0)).unwrap();
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Ending)
        );
        assert!(!flags.get_val().hidden);
    });
}
#[test]
fn removed_roots_and_retained_item_widgets_release_index_and_style_sources() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let context = root.context();
        root.root
            .handle()
            .push_with::<AccordionItem, _>(move |item, ctx| {
                item.configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    AccordionItemProps::default(),
                    AccordionItemEvents::default(),
                )?;
                Ok(())
            })
            .unwrap();
        frame(&mut root, ctx);
        root.drop_widget(ctx).unwrap();
        let mut empty = Rect::build(ctx).unwrap();
        settled_semantic_snapshot(&mut *empty, ctx, (480.0, 360.0)).unwrap();
    });
}

#[test]
fn a_retired_logical_root_cannot_leave_stale_flags_in_an_external_item_source() {
    with_build_context(|ctx| {
        for prepared in [false, true] {
            let mut root = Accordion::build(ctx).unwrap();
            root.configure(
                ctx,
                &AccordionState::new(vec!["entry".into()]),
                AccordionEvents::default(),
            )
            .unwrap();
            let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
            item.configure(
                ctx,
                &Theme::default(),
                &root.context(),
                AccordionItemProps {
                    value: Some("entry"),
                    ..Default::default()
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
            if prepared {
                item.before_compute_layout(ctx, true).unwrap();
            }
            let retained = item.context().view_state().unwrap();
            assert!(retained.get_val().open);
            assert_eq!(retained.get_val().index, if prepared { 0 } else { -1 });
            ctx.remove(root.id()).unwrap();
            assert!(item.context().snapshot().is_err());
            assert_eq!(
                retained.get_val(),
                AccordionItemState::default(),
                "Root retirement before layout: {}",
                !prepared
            );
        }
    });
}

#[test]
fn replaced_callback_destructors_read_the_complete_new_item_configuration() {
    struct ReadOnDrop {
        context: AccordionItemContext,
        observed: Rc<RefCell<Option<AccordionItemSnapshot>>>,
    }
    impl Drop for ReadOnDrop {
        fn drop(&mut self) {
            *self.observed.borrow_mut() = Some(self.context.snapshot().unwrap());
        }
    }
    with_build_context(|ctx| {
        let mut a = Accordion::build(ctx).unwrap();
        let mut b = Accordion::build(ctx).unwrap();
        a.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let target = AccordionState::new(vec!["entry".into()]);
        target.disabled.set(true);
        target.orientation.set(AccordionOrientation::Horizontal);
        b.configure(ctx, &target, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let observed = Rc::new(RefCell::new(None));
        let resource = ReadOnDrop {
            context: item.context(),
            observed: observed.clone(),
        };
        item.configure(
            ctx,
            &Theme::default(),
            &a.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::new(move |_, _| {
                let _ = &resource;
                Ok(())
            }),
        )
        .unwrap();
        item.configure(
            ctx,
            &Theme::default(),
            &b.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let snapshot = observed.borrow().clone().expect("old callback released");
        assert!(snapshot.state.open);
        assert!(snapshot.state.disabled);
        assert_eq!(snapshot.state.orientation, AccordionOrientation::Horizontal);
        assert_eq!(snapshot.value, ["entry"]);
    });
}

#[test]
fn rapid_direction_changes_replace_the_next_frame_status_request() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &Theme::default(),
            &root.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let flags = item.context().view_state().unwrap();
        state.value.set(vec!["entry".into()]);
        state.value.set(vec![]);
        settled_semantic_snapshot(&mut *item, ctx, (480.0, 360.0)).unwrap();
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Ending)
        );
        state.value.set(vec!["entry".into()]);
        state.value.set(vec![]);
        state.value.set(vec!["entry".into()]);
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Starting)
        );
        settled_semantic_snapshot(&mut *item, ctx, (480.0, 360.0)).unwrap();
        assert!(flags.get_val().open);
        assert_eq!(
            flags.get_val().transition_status,
            Some(AccordionTransitionStatus::Idle)
        );
        item.drop_widget(ctx).unwrap();
        assert_eq!(flags.get_val(), AccordionItemState::default());
        state.value.set(vec![]);
        let mut empty = Rect::build(ctx).unwrap();
        settled_semantic_snapshot(&mut *empty, ctx, (480.0, 360.0)).unwrap();
        assert_eq!(flags.get_val(), AccordionItemState::default());
    });
}

#[test]
fn root_callback_destructors_read_coherent_item_flags_and_root_values() {
    struct ReadOnDrop {
        context: AccordionItemContext,
        observed: Rc<RefCell<Option<AccordionItemSnapshot>>>,
    }
    impl Drop for ReadOnDrop {
        fn drop(&mut self) {
            *self.observed.borrow_mut() = Some(self.context.snapshot().unwrap());
        }
    }
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let previous = AccordionState::default();
        root.configure(ctx, &previous, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &Theme::default(),
            &root.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let observed = Rc::new(RefCell::new(None));
        let resource = ReadOnDrop {
            context: item.context(),
            observed: observed.clone(),
        };
        root.configure(
            ctx,
            &previous,
            AccordionEvents::new(move |_, _| {
                let _ = &resource;
                Ok(())
            }),
        )
        .unwrap();
        let replacement = AccordionState::new(vec!["entry".into()]);
        replacement.disabled.set(true);
        replacement
            .orientation
            .set(AccordionOrientation::Horizontal);
        root.configure(ctx, &replacement, AccordionEvents::default())
            .unwrap();
        let snapshot = observed
            .borrow()
            .clone()
            .expect("old root callback released");
        assert!(snapshot.state.open);
        assert!(snapshot.state.disabled);
        assert_eq!(snapshot.state.orientation, AccordionOrientation::Horizontal);
        assert_eq!(snapshot.value, ["entry"]);
        previous.value.set(vec![]);
        assert_eq!(item.context().snapshot().unwrap(), snapshot);
    });
}
