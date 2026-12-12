//! Native input session expiry without real-time sleeps.
use super::super::popup_tests::add_option;
use super::*;
use gfx_ui::{elements::Rect, testing::with_build_context};
use serde_json::json;
#[test]
fn select_all_proposes_only_enabled_visible_rows_and_restores_controlled_values_on_error() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = NativeSelectState::controlled(State::new(NativeSelectValue::Multiple(vec![
            "a".into(),
        ])));
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        model
            .configure(
                ctx,
                &state,
                NativeSelectEvents {
                    on_input: Some(Rc::new(move |event| {
                        count.set(count.get() + 1);
                        assert_eq!(event.selected_values, ["a", "c", "c"]);
                        anyhow::bail!("host error")
                    })),
                    on_change: Some(Rc::new(|_| panic!("input failed"))),
                },
            )
            .unwrap();
        let rows = [
            json!({"id":"a","value":"a","disabled":true}),
            json!({"id":"b","value":"b","hidden":true}),
            json!({"id":"c","value":"c"}),
            json!({"id":"d","value":"c"}),
            json!({"id":"e","value":"e","disabled":true}),
        ]
        .map(|spec| add_option(ctx, &model, root.id(), &spec));
        model.prepare(ctx).unwrap();
        let all = || model.key(&Key::Character("a".into()), ModifiersState::CONTROL);
        state.disabled.set(true);
        all().unwrap();
        assert_eq!(calls.get(), 0);
        state.disabled.set(false);
        assert_eq!(all().unwrap_err().to_string(), "host error");
        assert_eq!(calls.get(), 1);
        assert_eq!(model.snapshot().selected_values, ["a"]);
        assert!(
            model
                .form_snapshot(Some("fruit"))
                .unwrap()
                .entries
                .is_empty()
        );
        drop(rows);
    });
}

#[test]
fn an_expired_owner_search_allows_space_to_open_the_popup_again() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        model
            .configure(
                ctx,
                &NativeSelectState::default(),
                NativeSelectEvents::default(),
            )
            .unwrap();
        let a = add_option(
            ctx,
            &model,
            root.id(),
            &json!({"id":"a","value":"a","text":"Apple"}),
        );
        let b = add_option(
            ctx,
            &model,
            root.id(),
            &json!({"id":"b","value":"b","text":"Banana"}),
        );
        model.prepare(ctx).unwrap();
        model
            .key(&Key::Character("b".into()), ModifiersState::empty())
            .unwrap();
        // Advance just the session's elapsed-time input, without a sleeping or flaky timing test.
        model.0.typing.borrow_mut().last =
            Some(std::time::Instant::now() - std::time::Duration::from_secs(2));
        model
            .key(&Key::Named(NamedKey::Space), ModifiersState::empty())
            .unwrap();
        assert!(model.context().is_open().unwrap());
        assert_eq!(model.snapshot().value, "b");
        drop((a, b));
    });
}
