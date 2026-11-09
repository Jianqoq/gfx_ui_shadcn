use super::*;
use crate::accordion::{Accordion, AccordionEvents, AccordionState};
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

#[test]
fn callback_retirement_rejects_an_old_item_transaction() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |_, _| {
                count.set(count.get() + 1);
                Ok(())
            }),
        )
        .unwrap();
        let node = Rect::build(ctx).unwrap();
        let model = ItemModel::new(ctx, node.id());
        let owner = model.clone();
        model
            .configure(
                ctx,
                &root.context(),
                Some("retired"),
                None,
                AccordionItemEvents::new(move |_, _| {
                    owner.retire();
                    Ok(())
                }),
            )
            .unwrap();
        assert!(!model.context().request_open(true).unwrap());
        assert!(model.context().value().is_err());
        assert_eq!(calls.get(), 0);
        assert!(state.value.get_ref().is_empty());
    });
}

#[test]
fn root_replacement_inside_the_item_callback_retires_the_old_root_proposal() {
    with_build_context(|ctx| {
        let mut owner = Rect::build(ctx).unwrap();
        let root = super::super::model::Model::new(ctx, owner.as_mut()).unwrap();
        let first = AccordionState::default();
        let replacement = AccordionState::default();
        let next = replacement.clone();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        root.configure(
            &first,
            AccordionEvents::new(move |_, _| {
                count.set(count.get() + 1);
                Ok(())
            }),
        );
        let node = Rect::build(ctx).unwrap();
        let model = ItemModel::new(ctx, node.id());
        let owner = root.clone();
        model
            .configure(
                ctx,
                &root.context(),
                Some("a"),
                None,
                AccordionItemEvents::new(move |_, _| {
                    owner.configure(&next, AccordionEvents::default());
                    Ok(())
                }),
            )
            .unwrap();
        assert!(!model.context().request_open(true).unwrap());
        assert_eq!(
            calls.get(),
            0,
            "the old Root callback ran after configuration replacement"
        );
        assert!(first.value.get_ref().is_empty());
        assert!(replacement.value.get_ref().is_empty());
    });
}

#[test]
fn disabled_input_is_blocked_before_callbacks_and_rechecked_after_item_and_root_callbacks() {
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::default();
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let node = Rect::build(ctx).unwrap();
        let model = ItemModel::new(ctx, node.id());
        let disabled = StateCell::new(true);
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let own = disabled.clone();
        model
            .configure(
                ctx,
                &root.context(),
                Some("a"),
                Some(&disabled),
                AccordionItemEvents::new(move |_, _| {
                    count.set(count.get() + 1);
                    own.set(true);
                    Ok(())
                }),
            )
            .unwrap();
        let input = || AccordionChangeEvent::new(AccordionChangeReason::TriggerPress, None, None);
        assert!(!model.request(true, &mut input()).unwrap());
        assert_eq!(calls.get(), 0);
        disabled.set(false);
        assert!(!model.request(true, &mut input()).unwrap());
        assert_eq!(calls.get(), 1);
        assert!(state.value.get_ref().is_empty());
        disabled.set(false);
        model
            .configure(
                ctx,
                &root.context(),
                Some("a"),
                Some(&disabled),
                AccordionItemEvents::default(),
            )
            .unwrap();
        let root_disabled = state.disabled.clone();
        root.configure(
            ctx,
            &state,
            AccordionEvents::new(move |_, _| {
                root_disabled.set(true);
                Ok(())
            }),
        )
        .unwrap();
        assert!(!model.request(true, &mut input()).unwrap());
        assert!(state.value.get_ref().is_empty());
        assert!(model.context().request_open(true).unwrap());
        assert_eq!(&*state.value.get_ref(), &["a"]);
    });
}

#[test]
fn item_contexts_validate_window_and_do_not_keep_retired_owners_alive() {
    struct Released(Rc<Cell<bool>>);
    impl Drop for Released {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let node = Rect::build(ctx).unwrap();
        let model = ItemModel::new(ctx, node.id());
        let released = Rc::new(Cell::new(false));
        let guard = Released(released.clone());
        model
            .configure(
                ctx,
                &root.context(),
                Some("a"),
                None,
                AccordionItemEvents::new(move |_, _| {
                    let _guard = &guard;
                    Ok(())
                }),
            )
            .unwrap();
        let context = model.context();
        with_build_context(|other| {
            assert!(context.validate(other).is_err());
            assert!(
                model
                    .configure(
                        other,
                        &root.context(),
                        Some("invalid"),
                        None,
                        AccordionItemEvents::default()
                    )
                    .is_err()
            );
        });
        assert_eq!(context.value().unwrap(), "a");
        model.retire();
        assert!(released.get(), "retirement retained application callbacks");
        assert!(context.request_open(true).is_err());
        assert!(context.is_disabled().is_err());
    });
}

#[test]
fn replacing_an_item_callback_drops_it_outside_borrows_and_preserves_new_configuration() {
    struct ReadOnDrop(AccordionItemContext, Rc<Cell<bool>>);
    impl Drop for ReadOnDrop {
        fn drop(&mut self) {
            assert_eq!(self.0.value().unwrap(), "replacement");
            self.1.set(true);
        }
    }
    with_build_context(|ctx| {
        let mut root = Accordion::build(ctx).unwrap();
        root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let node = Rect::build(ctx).unwrap();
        let model = ItemModel::new(ctx, node.id());
        let read = Rc::new(Cell::new(false));
        let guard = ReadOnDrop(model.context(), read.clone());
        model
            .configure(
                ctx,
                &root.context(),
                Some("old"),
                None,
                AccordionItemEvents::new(move |_, _| {
                    let _guard = &guard;
                    Ok(())
                }),
            )
            .unwrap();
        model
            .configure(
                ctx,
                &root.context(),
                Some("replacement"),
                None,
                AccordionItemEvents::default(),
            )
            .unwrap();
        assert!(read.get());
    });
}
