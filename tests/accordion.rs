use gfx_ui_shadcn::{
    accordion::{Accordion, AccordionEvents, AccordionState},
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
