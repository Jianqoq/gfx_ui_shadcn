use super::*;
use gfx_ui::{elements::Rect, testing::with_build_context};

#[test]
fn a_primary_release_requires_both_the_original_live_row_and_the_latest_down_target() {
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
        use MouseButton::{Left, Middle, Right};

        let mut press = MousePress::new(Some(&original));
        press.down(Left, Some(&original));
        assert!(press.accepts_native_click(&original));
        assert!(!press.accepts_native_click(&other));
        let item = press.release(Some(&original), Left, false).unwrap();
        assert!(item.origin);
        assert!(
            !item.primary_click,
            "a stopped native click must not be replayed"
        );
        assert!(!press.accepts_native_click(&original));

        let mut press = MousePress::new(Some(&original));
        press.down(Right, Some(&original));
        press.down(Left, Some(&other));
        assert!(
            !press
                .release(Some(&original), Left, true)
                .unwrap()
                .primary_click
        );
        press.down(Left, Some(&original));
        assert!(
            !press
                .release(Some(&other), Left, false)
                .unwrap()
                .primary_click
        );

        press.down(Left, Some(&original));
        press.down(Right, Some(&original));
        assert!(
            !press
                .release(Some(&original), Right, true)
                .unwrap()
                .primary_click
        );
        assert!(
            !press
                .release(Some(&original), Left, true)
                .unwrap()
                .primary_click
        );
        press.down(Left, Some(&original));
        press.down(Right, Some(&original));
        assert!(press.accepts_native_click(&original));
        assert!(
            !press
                .release(Some(&original), Left, true)
                .unwrap()
                .primary_click
        );
        press.down(Left, Some(&original));
        assert!(!press.release(Some(&original), Left, true).unwrap().origin);

        let mut press = MousePress::new(Some(&original));
        press.down(Right, Some(&original));
        press.down(Left, Some(&other));
        press.release(Some(&original), Right, false);
        press.down(Right, Some(&original));
        assert!(!press.accepts_native_click(&original));
        assert!(
            press
                .release(Some(&original), Left, false)
                .unwrap()
                .primary_click
        );

        let mut press = MousePress::new(Some(&original));
        press.down(Middle, Some(&original));
        press.down(Left, Some(&original));
        let item = press.release(Some(&original), Left, true).unwrap();
        assert!(item.origin);
        assert!(!item.primary_click);

        model.begin_pointer(Some(&original), 20.).unwrap();
        original.retire();
        assert!(model.0.mouse_press.borrow().is_none());
        let replacement = add(ctx, first.as_mut(), "replacement");
        assert_eq!(replacement.id(), original.id());
        press.down(Left, Some(&replacement));
        let item = press.release(Some(&replacement), Left, false).unwrap();
        assert!(!item.origin);
        assert!(!item.primary_click);
    });
}
