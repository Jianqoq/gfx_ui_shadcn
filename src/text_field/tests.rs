use super::*;
use crate::bindings::Bindings;
use gfx_ui::lib::cosmic_text::Motion;
use gfx_ui::{build::Widget, elements::Text, testing::with_build_context};
fn setup(
    ctx: &mut gfx_ui::build::BuildContext,
    value: &str,
    mode: Mode,
    events: TextFieldEvents,
) -> (Box<Text>, TextFieldState, Bindings, Rc<Editor>) {
    let mut text = Text::build(ctx).unwrap();
    let state = TextFieldState::new(value);
    let scope = Bindings::default();
    let model = Editor::new(&scope, &state, text.editing_handle(), mode, events, None);
    (text, state, scope, model)
}
#[test]
fn native_editing_matches_the_verified_browser_unicode_and_line_insertion_cases() {
    with_build_context(|ctx| {
        let (_text, state, _scope, model) = setup(
            ctx,
            "e\u{301}👨‍👩‍👧‍👦",
            Mode::SingleLine,
            TextFieldEvents::default(),
        );
        model.move_cursor(ctx.font_system, Motion::BufferEnd, false);
        model.delete(ctx.font_system, true, false).unwrap();
        assert_eq!(&*state.value.get_ref(), "e\u{301}");
        model.delete(ctx.font_system, true, false).unwrap();
        assert_eq!(&*state.value.get_ref(), "e");
        model.set_value("").unwrap();
        model.insert("a\nb", TextChangeReason::Paste).unwrap();
        assert_eq!(&*state.value.get_ref(), "a b");
    });
}
#[test]
fn cancelled_and_failed_changes_restore_the_value_and_selection() {
    with_build_context(|ctx| {
        for failure in [false, true] {
            let events = TextFieldEvents::new(move |change| {
                if failure {
                    Err(anyhow::anyhow!("Rejected"))
                } else {
                    change.cancel();
                    Ok(())
                }
            });
            let (_text, state, _scope, model) = setup(ctx, "Keep", Mode::SingleLine, events);
            model.handle.selection().select_all();
            let before = model.handle.selection().get();
            let result = model.insert("Lost", TextChangeReason::Input);
            assert_eq!(result.is_err(), failure);
            assert_eq!(&*state.value.get_ref(), "Keep");
            assert_eq!(model.handle.text(), "Keep");
            assert_eq!(model.handle.selection().get(), before);
        }
    });
}
#[test]
fn reentrant_callback_and_source_observer_publications_keep_the_newer_value() {
    with_build_context(|ctx| {
        let mut text = Text::build(ctx).unwrap();
        let state = TextFieldState::new("Old");
        let source = state.value.clone();
        let scope = Bindings::default();
        let model = Editor::new(
            &scope,
            &state,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents::new(move |_| {
                source.set("Newer".to_owned());
                Ok(())
            }),
            None,
        );
        assert!(!model.insert("Lost", TextChangeReason::Input).unwrap());
        assert_eq!(model.handle.text(), "Newer");
        let (_text, state, _scope, model) =
            setup(ctx, "", Mode::SingleLine, TextFieldEvents::default());
        let source = state.value.clone();
        let watcher = state.value.watch(move || {
            if source.get_ref().as_str() == "Proposal" {
                source.set("Observer".to_owned());
            }
        });
        assert!(!model.insert("Proposal", TextChangeReason::Input).unwrap());
        assert_eq!(model.handle.text(), "Observer");
        drop(watcher);
    });
}
#[test]
fn readonly_disabled_and_retired_surfaces_cannot_mutate() {
    with_build_context(|ctx| {
        let (_text, state, scope, model) =
            setup(ctx, "Keep", Mode::SingleLine, TextFieldEvents::default());
        state.read_only.set(true);
        assert!(!model.insert("X", TextChangeReason::Input).unwrap());
        state.read_only.set(false);
        state.disabled.set(true);
        assert!(!model.set_value("X").unwrap());
        state.disabled.set(false);
        scope.clear();
        assert!(!model.insert("X", TextChangeReason::Input).unwrap());
        assert_eq!(&*state.value.get_ref(), "Keep");
    });
}
#[test]
fn composition_is_preview_only_until_one_undoable_commit() {
    with_build_context(|ctx| {
        let (_text, state, _scope, model) =
            setup(ctx, "", Mode::Multiline, TextFieldEvents::default());
        model.preedit("n");
        model.preedit("ni");
        assert_eq!(&*state.value.get_ref(), "");
        assert_eq!(model.handle.text(), "ni");
        model.commit_ime("你").unwrap();
        assert_eq!(&*state.value.get_ref(), "你");
        model.undo(false).unwrap();
        assert_eq!(&*state.value.get_ref(), "");
        model.undo(true).unwrap();
        assert_eq!(&*state.value.get_ref(), "你");
        state.value.set("External".to_owned());
        assert!(!model.undo(false).unwrap());
    });
}
#[test]
fn selection_replacement_and_multiline_data_roundtrip_through_history() {
    with_build_context(|ctx| {
        let (_text, state, _scope, model) = setup(
            ctx,
            "one\r\n\r\ntwo",
            Mode::Multiline,
            TextFieldEvents::default(),
        );
        assert_eq!(model.handle.text(), "one\n\ntwo");
        model.handle.selection().select_all();
        model.insert("next\nline", TextChangeReason::Paste).unwrap();
        assert_eq!(&*state.value.get_ref(), "next\nline");
        model.undo(false).unwrap();
        assert_eq!(&*state.value.get_ref(), "one\n\ntwo");
    });
}

#[test]
fn cancelled_undo_preserves_both_history_and_the_current_selection() {
    with_build_context(|ctx| {
        let veto = Rc::new(std::cell::Cell::new(false));
        let cancel = veto.clone();
        let (_text, state, _scope, model) = setup(
            ctx,
            "",
            Mode::SingleLine,
            TextFieldEvents::new(move |change| {
                if cancel.get() {
                    change.cancel();
                }
                Ok(())
            }),
        );
        model.insert("First", TextChangeReason::Input).unwrap();
        model.handle.selection().select_all();
        let selected = model.handle.selection().get();
        veto.set(true);
        assert!(!model.undo(false).unwrap());
        assert_eq!(&*state.value.get_ref(), "First");
        assert_eq!(model.handle.selection().get(), selected);
        veto.set(false);
        assert!(model.undo(false).unwrap());
        assert_eq!(&*state.value.get_ref(), "");
        assert!(model.undo(true).unwrap());
        assert_eq!(&*state.value.get_ref(), "First");
    });
}
#[test]
fn empty_preedit_cancels_preview_and_restores_the_original_selection() {
    with_build_context(|ctx| {
        let (_text, state, _scope, model) = setup(
            ctx,
            "Original",
            Mode::SingleLine,
            TextFieldEvents::default(),
        );
        model.handle.selection().select_all();
        let selected = model.handle.selection().get();
        model.preedit("ni");
        assert_eq!(model.handle.text(), "ni");
        model.preedit("");
        assert!(!model.composing());
        assert_eq!(model.handle.text(), "Original");
        assert_eq!(&*state.value.get_ref(), "Original");
        assert_eq!(model.handle.selection().get(), selected);
        assert!(!model.undo(false).unwrap());
    });
}

#[test]
fn composite_key_policy_sees_ime_and_selection_and_can_publish_without_editor_borrows() {
    with_build_context(|ctx| {
        let source = TextFieldState::new("Old");
        let value = source.value.clone();
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = calls.clone();
        let mut text = Text::build(ctx).unwrap();
        let scope = Bindings::default();
        let model = Editor::new(
            &scope,
            &source,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents {
                on_key_down: Some(Rc::new(move |_, event| {
                    log.borrow_mut().push((
                        event.value.to_owned(),
                        event.composing,
                        event.selection.has_range(),
                    ));
                    value.set("Newer".into());
                    Ok(matches!(
                        event.key,
                        gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Enter)
                    ))
                })),
                ..Default::default()
            },
            None,
        );
        model.handle.selection().select_all();
        assert!(
            model
                .intercept_key(
                    ctx,
                    &gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Enter),
                    Default::default(),
                    false,
                )
                .unwrap()
        );
        assert_eq!(model.handle.text(), "Newer");
        assert_eq!(calls.borrow().as_slice(), [("Old".into(), false, true)]);
        model.preedit("ni");
        assert!(
            !model
                .intercept_key(
                    ctx,
                    &gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::ArrowDown),
                    Default::default(),
                    false,
                )
                .unwrap()
        );
        assert!(calls.borrow().last().unwrap().1);
    });
}
#[test]
fn submit_callback_can_replace_its_controlled_value_without_borrowing_the_source() {
    for mode in [Mode::SingleLine, Mode::Multiline] {
        for fail in [false, true] {
            with_build_context(|ctx| {
                let mut text = Text::build(ctx).unwrap();
                let state = TextFieldState::new("#2a84d680");
                let source = state.value.clone();
                let calls = Rc::new(std::cell::Cell::new(0));
                let called = calls.clone();
                let scope = Bindings::default();
                let model = Editor::new(
                    &scope,
                    &state,
                    text.editing_handle(),
                    mode,
                    TextFieldEvents {
                        on_submit: Some(Rc::new(move |value| {
                            assert_eq!(value, "#2a84d680");
                            source.set("#2A84D680".into());
                            called.set(called.get() + 1);
                            anyhow::ensure!(!fail, "commit rejected");
                            Ok(())
                        })),
                        ..Default::default()
                    },
                    None,
                );
                assert_eq!(model.submit().is_err(), fail);
                assert_eq!(&*state.value.get_ref(), "#2A84D680");
                assert_eq!(model.handle.text(), "#2A84D680");
                assert_eq!(calls.get(), 1);
                scope.clear();
                model.submit().unwrap();
                assert_eq!(calls.get(), 1, "a retired input must not submit");
            });
        }
    }
}

#[test]
fn tab_entry_selects_the_single_line_value_without_resetting_other_focus_origins() {
    use gfx_ui::{
        elements::TextSelection, interaction::component_event::FocusOrigin,
        lib::cosmic_text::Cursor,
    };
    with_build_context(|ctx| {
        for mode in [Mode::SingleLine, Mode::Multiline] {
            for origin in [
                FocusOrigin::KeyboardNavigation { reverse: false },
                FocusOrigin::KeyboardNavigation { reverse: true },
                FocusOrigin::Pointer,
                FocusOrigin::Programmatic,
                FocusOrigin::Restoration,
                FocusOrigin::KeyboardInput,
            ] {
                let (_text, _state, _scope, editor) =
                    setup(ctx, "Cash", mode, TextFieldEvents::default());
                let selection = editor.handle.selection();
                let caret = TextSelection::collapsed(Cursor::new(0, 2));
                selection.set(caret);
                editor.focus(origin);
                let selects = mode == Mode::SingleLine
                    && matches!(origin, FocusOrigin::KeyboardNavigation { .. });
                assert_eq!(
                    selection.selected_text().as_deref(),
                    selects.then_some("Cash"),
                    "{origin:?}"
                );
                if !selects {
                    assert_eq!(selection.get(), caret);
                }
                selection.set(caret);
                editor.focus(FocusOrigin::KeyboardNavigation { reverse: false });
                assert_eq!(selection.get(), caret);
            }
        }
    });
}

#[test]
fn single_line_vertical_keys_reach_endpoints_and_extend_from_the_same_anchor() {
    use gfx_ui::{elements::TextSelection, lib::cosmic_text::Cursor};
    with_build_context(|ctx| {
        let (_text, _state, _scope, editor) =
            setup(ctx, "aéz", Mode::SingleLine, TextFieldEvents::default());
        let selection = editor.handle.selection();
        selection.set(TextSelection::collapsed(Cursor::new(0, 1)));
        editor.move_cursor(ctx.font_system, Motion::Down, false);
        assert_eq!(selection.get().active().unwrap().index, 4);
        assert!(!selection.get().has_range());

        selection.set(TextSelection::collapsed(Cursor::new(0, 3)));
        editor.move_cursor(ctx.font_system, Motion::Up, true);
        let range = selection.get();
        assert_eq!(range.anchor().unwrap().index, 3);
        assert_eq!(range.active().unwrap().index, 0);
    });
}
