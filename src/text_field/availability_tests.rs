//! Live command presentation must remain coherent when an observer invokes another edit.
use super::*;
use crate::bindings::Bindings;
use gfx_ui::{build::Widget, elements::Text, testing::with_build_context};
use std::cell::Cell;
#[test]
fn selection_and_history_availability_follow_real_sources_and_reentrant_undo() {
    with_build_context(|ctx| {
        let state = TextFieldState::password("");
        let mut text = Text::build(ctx).unwrap();
        text.obscured(&state.obscured);
        let scope = Bindings::default();
        let model = Editor::new(
            &scope,
            &state,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents::default(),
            None,
        );
        assert_eq!(model.history_available.get_val(), (false, false));
        let once = Rc::new(Cell::new(false));
        let fired = once.clone();
        let weak = Rc::downgrade(&model);
        let watcher = model.history_available.watch(move |available| {
            if available.0 && !fired.replace(true) {
                weak.upgrade().unwrap().undo(false).unwrap();
            }
        });
        model.insert("secret", TextChangeReason::Input).unwrap();
        assert!(once.get());
        assert!(model.handle.text().is_empty());
        assert_eq!(model.history_available.get_val(), (false, true));
        drop(watcher);
        model.undo(true).unwrap();
        assert_eq!(model.history_available.get_val(), (true, false));
        model.handle.selection().select_all();
        assert!(model.selection_available.get_val());
        model.handle.selection().collapse_to_start();
        assert!(!model.selection_available.get_val());
        state.value.set(String::new());
        assert_eq!(model.history_available.get_val(), (false, false));
        scope.clear();
        model.handle.selection().select_all();
        assert!(!model.active.get_val());
    });
}
