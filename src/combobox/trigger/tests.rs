use super::*;
use crate::combobox::{Combobox, ComboboxState};
use gfx_ui::{input::MouseButton, testing::with_build_context};
struct Lease(Rc<Cell<bool>>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.set(true);
    }
}
#[test]
fn trigger_reconfiguration_keeps_caller_owned_body_handlers_alive() {
    with_build_context(|ctx| {
        let owner = Combobox::<String>::build(ctx).unwrap();
        owner
            .configure(
                ctx,
                &ComboboxState::new(None),
                Default::default(),
                None,
                Some("en-US"),
            )
            .unwrap();
        let mut trigger = ComboboxTrigger::<String, Rect>::build(ctx).unwrap();
        trigger
            .configure(ctx, &Theme::default(), &owner.context(), Default::default())
            .unwrap();
        let dropped = Rc::new(Cell::new(false));
        let lease = Lease(dropped.clone());
        trigger
            .body_mut()
            .on_mouse_down(ctx, MouseButton::Left, move |_| {
                let _keep_alive = &lease;
                Ok(())
            });
        trigger
            .configure(ctx, &Theme::default(), &owner.context(), Default::default())
            .unwrap();
        assert!(
            !dropped.get(),
            "parent prop updates must not remove caller-owned child handlers"
        );
    });
}

#[test]
fn opening_resets_the_closed_trigger_typeahead_session() {
    with_build_context(|ctx| {
        let owner = Combobox::<String>::build(ctx).unwrap();
        let state = ComboboxState::new(None);
        owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let mut trigger = ComboboxTrigger::<String, Rect>::build(ctx).unwrap();
        trigger
            .configure(ctx, &Theme::default(), &owner.context(), Default::default())
            .unwrap();
        let now = std::time::Instant::now();
        trigger
            .typing
            .borrow_mut()
            .find(&[("Banana".into(), false)], 'b', None, now);
        assert!(trigger.typing.borrow().active_at(now));
        state.open.set(true);
        owner.context().model().unwrap().prepare(ctx).unwrap();
        assert!(
            !trigger.typing.borrow().active_at(now),
            "a new popup session must not extend keys from a closed typeahead session"
        );
    });
}
