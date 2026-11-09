//! A selected range owns the foreground; an insertion caret must not cover it.
use super::*;
use gfx_ui::testing::{semantic_snapshot, with_build_context};
#[test]
fn an_insertion_caret_is_visible_only_for_a_collapsed_editable_selection() {
    with_build_context(|ctx| {
        for mode in [Mode::SingleLine, Mode::Multiline] {
            let state = TextFieldState::new("one two");
            let mut control = TextControl::build(ctx).unwrap();
            control
                .configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    TextFieldProps::default(),
                    TextFieldEvents::default(),
                    mode,
                )
                .unwrap();
            let model = control.editor_ref().upgrade().unwrap();
            model.focused.set(true);
            semantic_snapshot(control.as_mut(), ctx, (300., 160.)).unwrap();
            assert!(control.caret.is_visible());
            model.handle.selection().select_all();
            semantic_snapshot(control.as_mut(), ctx, (300., 160.)).unwrap();
            assert!(
                !control.caret.is_visible(),
                "a range must not have an insertion caret"
            );
            model.handle.selection().collapse_to_start();
            semantic_snapshot(control.as_mut(), ctx, (300., 160.)).unwrap();
            assert!(control.caret.is_visible());
            state.read_only.set(true);
            semantic_snapshot(control.as_mut(), ctx, (300., 160.)).unwrap();
            assert!(!control.caret.is_visible());
        }
    });
}
