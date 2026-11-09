use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionEvents, AccordionItem, AccordionItemEvents, AccordionItemProps,
        AccordionState,
    },
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::State,
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[test]
fn native_root_keeps_arbitrary_content_and_separates_accordion_instances() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let first = AccordionState::default();
        root.configure(ctx, &first, AccordionEvents::default())
            .unwrap();
        root.root
            .handle()
            .push_with::<Rect, _>(|child, _| {
                child
                    .width(pct(100.0))
                    .height(px(24.0))
                    .semantic_role(SemanticRole::Label)
                    .accessible_name("Arbitrary content");
                Ok(())
            })
            .unwrap();
        let before = root.id();
        let snapshot = semantic_snapshot(&mut *root, ctx, (480.0, 320.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|n| n.name.as_deref() == Some("Arbitrary content"))
        );
        let bounds = root.root.get_base().world_bounds();
        assert_eq!((bounds.width(), bounds.height()), (480.0, 24.0));
        assert!(snapshot.nodes.iter().all(|n| !n.focusable && !n.clickable));
        let mut other = Accordion::build(ctx).unwrap();
        let second = AccordionState::default();
        other
            .configure(ctx, &second, AccordionEvents::default())
            .unwrap();
        root.context().request_open("one", true).unwrap();
        assert_eq!(&*first.value.get_ref(), &["one"]);
        assert!(second.value.get_ref().is_empty());
        assert_eq!(root.id(), before);
        assert_eq!(root.root.len(), 1);
    });
}

#[test]
fn single_selection_matches_first_value_rule_without_normalizing_application_values() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::new(vec!["a".into(), "b".into()]);
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        // The installed primitive compares value[0] in single mode, not includes(value).
        // It accepts application arrays verbatim until a proposal is accepted.
        root.context().request_open("b", false).unwrap();
        assert_eq!(&*state.value.get_ref(), &["b"]);
        root.context().request_open("b", true).unwrap();
        assert!(state.value.get_ref().is_empty());
    });
}

#[test]
fn multiple_selection_appends_and_closes_all_matching_values_in_source_order() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::new(vec!["a".into(), "b".into(), "a".into()]);
        state.multiple.set(true);
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        root.context().request_open("a", false).unwrap();
        assert_eq!(&*state.value.get_ref(), &["b"]);
        root.context().request_open("c", true).unwrap();
        root.context().request_open("c", true).unwrap();
        assert_eq!(&*state.value.get_ref(), &["b", "c", "c"]);
    });
}

#[test]
fn controlled_changes_notify_without_publishing_and_cancellation_preserves_state() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let value = State::new(vec!["a".into()]);
        let state = AccordionState::controlled(value.clone());
        let proposals = Rc::new(RefCell::new(Vec::new()));
        let seen = proposals.clone();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |next, _| {
                seen.borrow_mut().push(next.to_vec());
                Ok(())
            }),
        )
        .unwrap();
        assert!(root.context().request_open("b", true).unwrap());
        assert_eq!(&*value.get_ref(), &["a"]);
        assert_eq!(&*proposals.borrow(), &[vec![String::from("b")]]);
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(|_, details| {
                details.cancel();
                Ok(())
            }),
        )
        .unwrap();
        assert!(!root.context().request_open("b", true).unwrap());
        assert_eq!(&*value.get_ref(), &["a"]);
    });
}

#[test]
fn callback_errors_and_explicit_publications_cannot_commit_an_older_proposal() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(|_, _| Err(anyhow::anyhow!("rejected"))),
        )
        .unwrap();
        assert!(root.context().request_open("b", true).is_err());
        assert!(state.value.get_ref().is_empty());
        let published = state.value.clone();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |_, _| {
                // A round trip to the old value is still an explicit application publication.
                published.set(vec!["new".into()]);
                published.set(Vec::new());
                Ok(())
            }),
        )
        .unwrap();
        root.context().request_open("b", true).unwrap();
        assert!(state.value.get_ref().is_empty());
    });
}

#[test]
fn replacing_configuration_keeps_context_identity_and_retires_previous_sources() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let a = AccordionState::default();
        let b = AccordionState::default();
        root.configure(ctx, &a, AccordionEvents::default()).unwrap();
        let context = root.context();
        root.configure(ctx, &b, AccordionEvents::default()).unwrap();
        a.value.set(vec!["retired".into()]);
        context.request_open("current", true).unwrap();
        assert_eq!(&*b.value.get_ref(), &["current"]);
        assert_eq!(&*a.value.get_ref(), &["retired"]);
    });
}

#[test]
fn caller_content_is_a_direct_child_of_the_public_accordion_root() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let built = Rc::new(Cell::new(None));
        let output = built.clone();
        root.root
            .handle()
            .push_with::<Rect, _>(move |child, _| {
                output.set(Some(child.id()));
                child.width(px(80.0)).height(px(20.0));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *root, ctx, (320.0, 240.0)).unwrap();
        assert_eq!(
            ctx.tree.parent(built.get().unwrap()).unwrap(),
            Some(root.id()),
            "source Root must not add a layout wrapper"
        );
    });
}

#[test]
fn item_owns_a_stable_generated_value_and_reads_live_root_configuration() {
    with_build_context(|ctx| {
        let theme = gfx_ui_shadcn::theme::Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        let first = AccordionState::default();
        root.configure(ctx, &first, AccordionEvents::default())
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
        let context = item.context();
        let generated = context.value().unwrap();
        let mut other: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        other
            .configure(
                ctx,
                &theme,
                &root.context(),
                AccordionItemProps::default(),
                AccordionItemEvents::default(),
            )
            .unwrap();
        assert_ne!(generated, other.context().value().unwrap());
        context.request_open(true).unwrap();
        assert_eq!(&*first.value.get_ref(), std::slice::from_ref(&generated));
        assert!(context.is_open().unwrap());
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        assert_eq!(context.value().unwrap(), generated);
        let replacement = AccordionState::default();
        root.configure(ctx, &replacement, AccordionEvents::default())
            .unwrap();
        assert!(!context.is_open().unwrap());
        replacement.disabled.set(true);
        assert!(context.is_disabled().unwrap());
        context.request_open(true).unwrap();
        assert_eq!(&*replacement.value.get_ref(), &[generated]);
    });
}

#[test]
fn item_callback_precedes_root_and_shares_cancellation_and_explicit_publications() {
    with_build_context(|ctx| {
        let theme = gfx_ui_shadcn::theme::Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        let order = Rc::new(RefCell::new(Vec::new()));
        let seen = order.clone();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |_, _| {
                seen.borrow_mut().push("root");
                Ok(())
            }),
        )
        .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let seen = order.clone();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("a"),
                ..Default::default()
            },
            AccordionItemEvents::new(move |next, _| {
                assert!(next);
                seen.borrow_mut().push("item");
                Ok(())
            }),
        )
        .unwrap();
        item.context().request_open(true).unwrap();
        assert_eq!(&*order.borrow(), &["item", "root"]);
        assert_eq!(&*state.value.get_ref(), &["a"]);
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("a"),
                ..Default::default()
            },
            AccordionItemEvents::new(|_, details| {
                details.cancel();
                Ok(())
            }),
        )
        .unwrap();
        order.borrow_mut().clear();
        assert!(!item.context().request_open(false).unwrap());
        assert!(order.borrow().is_empty(), "canceled Item called Root");
        assert_eq!(&*state.value.get_ref(), &["a"]);
        let published = state.value.clone();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("a"),
                ..Default::default()
            },
            AccordionItemEvents::new(move |_, _| {
                published.set(vec!["application".into()]);
                Ok(())
            }),
        )
        .unwrap();
        item.context().request_open(false).unwrap();
        assert_eq!(
            &*state.value.get_ref(),
            &["application"],
            "Item publication was overwritten by an older Root proposal"
        );
    });
}

#[test]
fn item_border_follows_actual_sibling_order_including_non_items() {
    with_build_context(|ctx| {
        let theme = gfx_ui_shadcn::theme::Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let context = root.context();
        let item_id = Rc::new(Cell::new(None));
        let output = item_id.clone();
        root.root
            .handle()
            .push_with::<AccordionItem<Rect>, _>(move |item, ctx| {
                output.set(Some(item.id()));
                item.configure(
                    ctx,
                    &theme,
                    &context,
                    AccordionItemProps::default(),
                    AccordionItemEvents::default(),
                )?;
                item.content.width(px(100.0)).height(px(30.0));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *root, ctx, (320.0, 240.0)).unwrap();
        let id = item_id.get().unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().1, 30.0);
        let (tail, _) = root
            .root
            .handle()
            .push_with::<Rect, _>(|child, _| {
                child.height(px(20.0));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *root, ctx, (320.0, 240.0)).unwrap();
        assert_eq!(
            ctx.tree.size(id).unwrap().1,
            31.0,
            "non-Item sibling must still make this not-last"
        );
        root.root.handle().remove(tail).unwrap();
        semantic_snapshot(&mut *root, ctx, (320.0, 240.0)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().1, 30.0);
    });
}

#[test]
fn explicit_item_values_are_not_indexes_and_duplicate_values_share_open_state() {
    with_build_context(|ctx| {
        let theme = gfx_ui_shadcn::theme::Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::controlled(State::new(vec!["shared".into()]));
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let own_disabled = gfx_ui_shadcn::gfx_ui::var::StateCell::new(false);
        let mut first: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        first
            .configure(
                ctx,
                &theme,
                &root.context(),
                AccordionItemProps {
                    value: Some("shared"),
                    disabled: Some(&own_disabled),
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
        let mut second: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        second
            .configure(
                ctx,
                &theme,
                &root.context(),
                AccordionItemProps {
                    value: Some("shared"),
                    ..Default::default()
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
        assert!(first.context().is_open().unwrap());
        assert!(second.context().is_open().unwrap());
        own_disabled.set(true);
        assert!(first.context().is_disabled().unwrap());
        assert!(!second.context().is_disabled().unwrap());
        first.context().request_open(false).unwrap();
        assert!(
            first.context().is_open().unwrap(),
            "controlled Item committed without its owner"
        );
        state.value.set(Vec::new());
        assert!(!first.context().is_open().unwrap());
        assert!(!second.context().is_open().unwrap());
    });
}

#[test]
fn failed_or_root_canceled_item_requests_never_publish_and_replacement_retires_sources() {
    with_build_context(|ctx| {
        let theme = gfx_ui_shadcn::theme::Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        let root_calls = Rc::new(Cell::new(0));
        let count = root_calls.clone();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |_, details| {
                count.set(count.get() + 1);
                details.cancel();
                Ok(())
            }),
        )
        .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        let old_disabled = gfx_ui_shadcn::gfx_ui::var::StateCell::new(false);
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                disabled: Some(&old_disabled),
                ..Default::default()
            },
            AccordionItemEvents::new(|_, _| anyhow::bail!("Item rejected")),
        )
        .unwrap();
        assert!(item.context().request_open(true).is_err());
        assert_eq!(root_calls.get(), 0);
        assert!(state.value.get_ref().is_empty());
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        old_disabled.set(true);
        assert!(!item.context().is_disabled().unwrap());
        assert!(!item.context().request_open(true).unwrap());
        assert_eq!(root_calls.get(), 1);
        assert!(state.value.get_ref().is_empty());
        let snapshot = semantic_snapshot(&mut *item, ctx, (320.0, 240.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .all(|node| !node.focusable && !node.clickable)
        );
    });
}

#[test]
fn actual_item_removal_retires_weak_context_and_application_callback_resources() {
    struct Released(Rc<Cell<bool>>);
    impl Drop for Released {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    with_build_context(|ctx| {
        let theme = gfx_ui_shadcn::theme::Theme::default();
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let parent = root.context();
        let released = Rc::new(Cell::new(false));
        let context = Rc::new(RefCell::new(None));
        let output = context.clone();
        let guard = Released(released.clone());
        let (id, _) = root
            .root
            .handle()
            .push_with::<AccordionItem, _>(move |item, ctx| {
                item.configure(
                    ctx,
                    &theme,
                    &parent,
                    AccordionItemProps::default(),
                    AccordionItemEvents::new(move |_, _| {
                        let _guard = &guard;
                        Ok(())
                    }),
                )?;
                *output.borrow_mut() = Some(item.context());
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *root, ctx, (320.0, 240.0)).unwrap();
        let context = context.borrow().as_ref().unwrap().clone();
        assert!(!released.get());
        root.root.handle().remove(id).unwrap();
        semantic_snapshot(&mut *root, ctx, (320.0, 240.0)).unwrap();
        assert!(released.get());
        assert!(context.value().is_err());
        assert!(context.request_open(true).is_err());
    });
}

#[test]
fn a_retained_root_retires_callbacks_and_sources_when_its_native_window_closes() {
    struct CallbackPayload(Rc<Cell<bool>>);
    impl Drop for CallbackPayload {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let released = Rc::new(Cell::new(false));
    let payload = CallbackPayload(released.clone());
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let (root, state) = with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |_, _| {
                let _keep = &payload;
                count.set(count.get() + 1);
                Ok(())
            }),
        )
        .unwrap();
        (root, state)
    });
    assert!(
        released.get(),
        "native context teardown retained the Root's application callback"
    );
    assert!(root.context().request_open("late", true).is_err());
    assert_eq!(calls.get(), 0);
    assert!(state.value.get_ref().is_empty());
}

#[test]
fn a_retained_item_releases_its_own_callback_when_the_native_window_closes() {
    struct CallbackPayload(Rc<Cell<bool>>);
    impl Drop for CallbackPayload {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let released = Rc::new(Cell::new(false));
    let payload = CallbackPayload(released.clone());
    let item = with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &gfx_ui_shadcn::theme::Theme::default(),
            &root.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::new(move |_, _| {
                let _keep = &payload;
                Ok(())
            }),
        )
        .unwrap();
        item
    });
    assert!(
        released.get(),
        "native window teardown retained the Item's application callback"
    );
    assert!(
        item.context().value().is_err(),
        "a retained Item remained live after its window closed"
    );
    assert!(item.context().request_open(true).is_err());
}
