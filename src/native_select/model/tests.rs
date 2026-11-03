use super::*;
use crate::native_select::{NativeSelectOptionProps, NativeSelectValue};
use gfx_ui::{elements::Rect, testing::with_build_context};
#[test]
fn html_notifications_cannot_leave_controlled_or_uncontrolled_state_half_published_after_error() {
    for controlled in [false, true] {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let mut a = Rect::build(ctx).unwrap();
            let mut b = Rect::build(ctx).unwrap();
            ctx.add_child(root.id(), a.id()).unwrap();
            ctx.add_child(root.id(), b.id()).unwrap();
            let state = if controlled {
                NativeSelectState::controlled(State::new(NativeSelectValue::Single(Some(
                    "a".into(),
                ))))
            } else {
                NativeSelectState::single("a")
            };
            model
                .configure(
                    ctx,
                    &state,
                    NativeSelectEvents {
                        on_input: Some(Rc::new(|_| anyhow::bail!("host handler failed"))),
                        ..Default::default()
                    },
                )
                .unwrap();
            let _a = Node::new(
                ctx,
                a.as_mut(),
                &model,
                NativeSelectOptionProps::new("a", "Apple"),
            )
            .unwrap();
            let _b = Node::new(
                ctx,
                b.as_mut(),
                &model,
                NativeSelectOptionProps::new("b", "Banana"),
            )
            .unwrap();
            model.prepare(ctx).unwrap();
            assert!(model.choose(b.id(), false, false).is_err());
            let wanted = if controlled { "a" } else { "b" };
            assert_eq!(model.snapshot().value, wanted);
            assert_eq!(state.value.get_ref().values(), [wanted.to_owned()]);
        });
    }
}
#[test]
fn root_and_options_reject_cross_window_contexts() {
    with_build_context(|outer| {
        let root = Rect::build(outer).unwrap();
        let model = Model::new(outer, root.as_ref()).unwrap();
        with_build_context(|foreign| {
            assert!(
                model
                    .validate(foreign)
                    .unwrap_err()
                    .to_string()
                    .contains("another window")
            );
        });
        model.validate(outer).unwrap();
    });
}

#[test]
fn native_keyboard_navigation_uses_selectedness_for_single_and_cursor_for_multiple() {
    use gfx_ui::input::{Key, ModifiersState, NamedKey};
    for controlled in [false, true] {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let requested = State::new(NativeSelectValue::Single(Some("b".into())));
            let state = if controlled {
                NativeSelectState::controlled(requested)
            } else {
                NativeSelectState::single("b")
            };
            let proposals = Rc::new(RefCell::new(Vec::new()));
            let log = proposals.clone();
            model
                .configure(
                    ctx,
                    &state,
                    NativeSelectEvents {
                        on_change: Some(Rc::new(move |e| {
                            log.borrow_mut().push(e.value.clone());
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            let mut options = Vec::new();
            for (value, label) in [("a", "Apple"), ("b", "Banana"), ("c", "Cherry")] {
                let mut widget = Rect::build(ctx).unwrap();
                ctx.add_child(root.id(), widget.id()).unwrap();
                let node = Node::new(
                    ctx,
                    widget.as_mut(),
                    &model,
                    NativeSelectOptionProps::new(value, label),
                )
                .unwrap();
                options.push((widget, node));
            }
            model.prepare(ctx).unwrap();
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::CONTROL)
                .unwrap();
            assert_eq!(model.snapshot().value, "b");
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::SHIFT)
                .unwrap();
            assert_eq!(model.snapshot().value, "b");
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::empty())
                .unwrap();
            model
                .key(&Key::Named(NamedKey::ArrowUp), ModifiersState::empty())
                .unwrap();
            assert_eq!(model.snapshot().value, "b");
            assert_eq!(
                proposals
                    .borrow()
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
                vec!["c", if controlled { "a" } else { "b" }]
            );
        });
    }
}

#[test]
fn retired_option_cannot_commit_from_an_input_callback_copied_before_removal() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = NativeSelectState::default();
        model
            .configure(ctx, &state, NativeSelectEvents::default())
            .unwrap();
        let mut a = Rect::build(ctx).unwrap();
        let mut b = Rect::build(ctx).unwrap();
        ctx.add_child(root.id(), a.id()).unwrap();
        ctx.add_child(root.id(), b.id()).unwrap();
        let _a = Node::new(
            ctx,
            a.as_mut(),
            &model,
            NativeSelectOptionProps::new("a", "Apple"),
        )
        .unwrap();
        let old = Node::new(
            ctx,
            b.as_mut(),
            &model,
            NativeSelectOptionProps::new("b", "Banana"),
        )
        .unwrap();
        model.prepare(ctx).unwrap();
        old.retire();
        model.choose(b.id(), false, false).unwrap();
        assert_eq!(model.snapshot().value, "a");
    });
}

#[test]
fn option_reconfiguration_preserves_identity_but_retires_old_inputs_and_activations() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let mut row = Rect::build(ctx).unwrap();
        ctx.add_child(root.id(), row.id()).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        model
            .configure(
                ctx,
                &NativeSelectState::default(),
                NativeSelectEvents::default(),
            )
            .unwrap();
        let old = StateCell::new(false);
        let node = Node::new(
            ctx,
            row.as_mut(),
            &model,
            NativeSelectOptionProps {
                disabled: Some(&old),
                ..NativeSelectOptionProps::new("a", "Apple")
            },
        )
        .unwrap();
        model.prepare(ctx).unwrap();
        let version = node.version();
        let new = StateCell::new(false);
        assert!(
            node.reconfigure(
                &model,
                NativeSelectOptionProps {
                    disabled: Some(&new),
                    ..NativeSelectOptionProps::new("a", "Apricot")
                }
            )
            .unwrap()
        );
        assert!(
            node.activation_model(version).is_none(),
            "a copied old activation cannot select reconfigured content"
        );
        assert!(node.activation_model(node.version()).is_some());
        old.set(true);
        model.prepare(ctx).unwrap();
        assert!(!node.disabled().get_val(), "old input subscription retired");
        new.set(true);
        model.prepare(ctx).unwrap();
        assert!(node.disabled().get_val());
        assert!(
            model
                .form_snapshot(Some("fruit"))
                .unwrap()
                .entries
                .is_empty()
        );
        node.retire();
        new.set(false);
        assert!(
            node.disabled().get_val(),
            "removal retires the replacement source too"
        );
    });
}
