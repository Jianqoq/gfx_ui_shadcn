//! Native input session expiry without real-time sleeps.
use super::super::popup_tests::add_option;
use super::*;
use gfx_ui::{elements::Rect, testing::with_build_context};
use serde_json::json;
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
