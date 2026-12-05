use super::*;
use gfx_ui::{elements::Rect, testing::with_build_context};

#[test]
fn only_the_original_live_option_can_consume_an_item_press() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let mut first = Rect::build(ctx).unwrap();
        let mut second = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let state = SelectState::new(Some("first".to_owned()));
        state.open.set(true);
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let add = |ctx: &mut BuildContext, row: &mut Rect, name: &str| {
            Node::new(
                ctx,
                row,
                &model,
                name.to_owned(),
                name.to_owned(),
                StateCell::new(false),
            )
            .unwrap()
        };
        let original = add(ctx, first.as_mut(), "first");
        let other = add(ctx, second.as_mut(), "second");
        model.begin_item_pointer(&original, 20.).unwrap();
        assert!(!model.take_item_click(&other));
        assert!(model.take_item_click(&original));
        assert!(!model.take_item_click(&original));
        model.begin_item_pointer(&original, 20.).unwrap();
        original.retire();
        let replacement = add(ctx, first.as_mut(), "replacement");
        assert_eq!(replacement.id(), original.id());
        assert!(!model.take_item_click(&replacement));
        model.begin_item_pointer(&replacement, 20.).unwrap();
        state.open.set(false);
        state.open.set(true);
        assert!(!model.take_item_click(&replacement));

        model.begin_item_pointer(&replacement, 20.).unwrap();
        state.read_only.set(true);
        state.read_only.set(false);
        assert!(!model.take_item_click(&replacement));

        model.begin_item_pointer(&replacement, 20.).unwrap();
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        assert!(!model.take_item_click(&replacement));

        model.begin_item_pointer(&replacement, 20.).unwrap();
        model.retire();
        assert!(!model.take_item_click(&replacement));
    });
}
