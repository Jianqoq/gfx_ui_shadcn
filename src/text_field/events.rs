//! Native pointer, keyboard, IME and command routing into one retained editor.
use super::{Editor, InputType, Mode, TextChangeReason, TextSubmitHandler, geometry::Geometry};
use crate::bindings::Bindings;
use gfx_ui::{
    Command, Shortcut,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    input::{ElementState, Ime, Key, MouseButton, NamedKey},
    lib::cosmic_text::Motion,
};
use std::rc::Rc;
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut Rect,
    text: &mut Text,
    scope: &Bindings,
    geometry: &Rc<Geometry>,
    mode: Mode,
    on_search: Option<TextSubmitHandler>,
) -> gfx_ui::errors::Result<()> {
    let model = geometry.model.clone();
    let state = &model.state;
    let g = geometry.clone();
    text.on_layout_update(ctx, move |e| g.layout(e));
    let g = geometry.clone();
    text.on_pos_update(ctx, move |e| g.moved(e));
    if mode == Mode::Multiline {
        let g = geometry.clone();
        root.on_scroll_by(ctx, move |e| {
            let moved = g.scroll_by(e, -e.remaining_delta().1)?;
            e.consume_delta(0.0, -moved);
            Ok(())
        });
        const WHEEL_PIXELS: f32 = 40.0;
        let g = geometry.clone();
        root.on_wheel(ctx, move |e| {
            if !e.event.modifiers.control_key() {
                let moved = g.scroll_by(e, -e.remaining_delta().1 * WHEEL_PIXELS)?;
                e.consume_delta(0.0, -moved / WHEEL_PIXELS);
            }
            Ok(())
        });
    }
    let edit = model.clone();
    let g = geometry.clone();
    root.on_focused(ctx, move |e| {
        edit.focus(e.event.origin);
        edit.handle.selection().set_visible(true);
        e.set_ime_allowed(!edit.state.read_only.get_val())?;
        g.update(e)
    });
    let edit = model.clone();
    root.on_blurred(ctx, move |e| {
        edit.focused.set(false);
        edit.close_typing();
        edit.cancel_composition();
        edit.handle.selection().set_visible(false);
        e.cancel_ime_composition()?;
        e.set_ime_allowed(false)?;
        Ok(())
    });
    let edit = model.clone();
    let g = geometry.clone();
    root.on_mouse_down(ctx, MouseButton::Left, move |e| {
        if !edit.state.disabled.get_val() {
            edit.cancel_composition();
            let selection = edit.handle.selection();
            let previous = selection.get();
            selection.pointer_pressed(e.event.x, e.event.y)?;
            edit.selection_changed_from(previous);
            g.update(e)?;
        }
        Ok(())
    });
    let edit = model.clone();
    let g = geometry.clone();
    root.on_drag(ctx, move |e| {
        let selection = edit.handle.selection();
        let previous = selection.get();
        selection.extend_to(e.event.x, e.event.y);
        edit.selection_changed_from(previous);
        g.update(e)
    });
    let edit = model.clone();
    let g = geometry.clone();
    let control_id = root.id();
    let search = mode == Mode::Typed(InputType::Search);
    root.on_keyboard_input(ctx, move |e, modifiers| {
        if e.event.state != ElementState::Pressed
            || !edit.active.get_val()
            || edit.state.disabled.get_val()
        {
            return Ok(());
        }
        // A keyboard gesture retires the previous pointer click sequence even when it only
        // moves the caret. Otherwise the next independent click becomes a double/triple click.
        edit.handle.selection().reset_pointer_sequence();
        let key = e.event.logical_key.clone();
        let repeat = e.event.repeat;
        let consumed = edit.intercept_key(&mut e.build_context()?, &key, modifiers, repeat)?;
        if !edit.active.get_val() || edit.state.disabled.get_val() {
            return Ok(());
        }
        if consumed {
            return g.update(e);
        }
        let primary = if cfg!(target_os = "macos") {
            modifiers.super_key()
        } else {
            modifiers.control_key()
        };
        let word = if cfg!(target_os = "macos") {
            modifiers.alt_key()
        } else {
            modifiers.control_key()
        };
        match &e.event.logical_key {
            Key::Named(NamedKey::ArrowLeft) => edit.move_cursor(
                e.font_system,
                if word { Motion::LeftWord } else { Motion::Left },
                modifiers.shift_key(),
            ),
            Key::Named(NamedKey::ArrowRight) => edit.move_cursor(
                e.font_system,
                if word {
                    Motion::RightWord
                } else {
                    Motion::Right
                },
                modifiers.shift_key(),
            ),
            Key::Named(NamedKey::ArrowUp) => {
                edit.move_cursor(e.font_system, Motion::Up, modifiers.shift_key())
            }
            Key::Named(NamedKey::ArrowDown) => {
                edit.move_cursor(e.font_system, Motion::Down, modifiers.shift_key())
            }
            Key::Named(NamedKey::Home) => edit.move_cursor(
                e.font_system,
                if primary {
                    Motion::BufferStart
                } else {
                    Motion::Home
                },
                modifiers.shift_key(),
            ),
            Key::Named(NamedKey::End) => edit.move_cursor(
                e.font_system,
                if primary {
                    Motion::BufferEnd
                } else {
                    Motion::End
                },
                modifiers.shift_key(),
            ),
            Key::Named(NamedKey::Backspace) => {
                e.cancel_ime_composition()?;
                edit.delete(e.font_system, true, word)?;
            }
            Key::Named(NamedKey::Delete) => {
                e.cancel_ime_composition()?;
                edit.delete(e.font_system, false, word)?;
            }
            Key::Named(NamedKey::Escape) => {
                let composing = edit.composing();
                e.cancel_ime_composition()?;
                edit.cancel_composition();
                if search && !composing && edit.editable() && !edit.display.get_ref().is_empty() {
                    e.prevent_keyboard_activation();
                    if edit.clear_search()? {
                        super::search::notify(&edit, on_search.as_ref())?;
                    }
                }
            }
            Key::Named(NamedKey::Enter) => {
                if mode == Mode::Multiline {
                    edit.insert("\n", TextChangeReason::Input)?;
                } else if !search || !edit.composing() {
                    edit.submit()?;
                    crate::form::submit_from_control(e, control_id)?;
                    if search {
                        super::search::notify(&edit, on_search.as_ref())?;
                    }
                }
            }
            _ => {
                if !edit.composing()
                    && (!primary || modifiers.alt_graph_key())
                    && let Some(text) = &e.event.text
                    && !text.is_empty()
                    && !text.chars().all(char::is_control)
                {
                    edit.insert(text, TextChangeReason::Input)?;
                }
            }
        }
        if edit.active.get_val() {
            g.update(e)?;
        }
        Ok(())
    });
    let edit = model.clone();
    let g = geometry.clone();
    root.on_ime_input(ctx, move |e| {
        if edit.focused.get_val() {
            match &e.event {
                Ime::Preedit(text, _) => edit.preedit(text),
                Ime::Commit(text) => {
                    edit.commit_ime(text)?;
                }
                Ime::Disabled => edit.cancel_composition(),
                _ => {}
            }
        }
        g.update(e)
    });
    install_commands(ctx, root, scope, &model, geometry)?;
    let edit = model.clone();
    scope.watch(&state.disabled, move |disabled| {
        if disabled {
            edit.close_typing();
            edit.cancel_composition();
            edit.focused.set(false);
            edit.handle.selection().set_visible(false);
        }
    });
    let edit = model.clone();
    scope.watch(&state.read_only, move |read_only| {
        if read_only {
            edit.close_typing();
            edit.cancel_composition();
        }
    });
    Ok(())
}
fn install_commands(
    ctx: &mut BuildContext,
    root: &mut Rect,
    scope: &Bindings,
    model: &Rc<Editor>,
    geometry: &Rc<Geometry>,
) -> gfx_ui::errors::Result<()> {
    for (id, label, key, shift, operation, mutates) in [
        ("edit.undo", "Undo", "z", false, 0, true),
        ("edit.redo", "Redo", "z", true, 1, true),
        ("edit.cut", "Cut", "x", false, 2, true),
        ("edit.copy", "Copy", "c", false, 3, false),
        ("edit.paste", "Paste", "v", false, 4, true),
        ("edit.select_all", "Select all", "a", false, 5, false),
    ] {
        let edit = model.clone();
        let g = geometry.clone();
        let mut shortcut = Shortcut::new(Key::Character(key.to_owned()));
        shortcut = if cfg!(target_os = "macos") {
            shortcut.super_key()
        } else {
            shortcut.control()
        };
        if shift {
            shortcut = shortcut.shift();
        }
        let command = Command::new(id, label, move |e| {
            if !edit.active.get_val() || edit.state.disabled.get_val() {
                return Ok(());
            }
            edit.handle.selection().reset_pointer_sequence();
            if mutates {
                e.cancel_ime_composition()?;
                edit.cancel_composition();
            }
            match operation {
                0 => {
                    edit.undo(false)?;
                }
                1 => {
                    edit.undo(true)?;
                }
                2 => {
                    edit.cut()?;
                }
                3 => edit.copy()?,
                4 => {
                    edit.insert(&gfx_ui::clipboard::get_text()?, TextChangeReason::Paste)?;
                }
                _ => {
                    edit.handle.selection().select_all();
                    edit.selection_changed();
                }
            }
            g.update(e)
        })
        .shortcut(shortcut);
        let enabled = command.enabled().clone();
        let active = model.active.clone();
        let disabled = model.state.disabled.clone();
        let ro = model.state.read_only.clone();
        let obscured = model.state.obscured.clone();
        let history = model.history_available.clone();
        let selected = model.selection_available.clone();
        let available = scope.cell(
            [
                active.dependency(),
                disabled.dependency(),
                ro.dependency(),
                obscured.dependency(),
                history.dependency(),
                selected.dependency(),
            ],
            move || {
                active.get_val()
                    && !disabled.get_val()
                    && (!mutates || !ro.get_val())
                    && match operation {
                        0 => history.get_val().0,
                        1 => history.get_val().1,
                        2 | 3 => selected.get_val() && !obscured.get_val(),
                        _ => true,
                    }
            },
        );
        scope.watch(available.as_state(), move |value| {
            enabled.set_if_changed(value)
        });
        root.register_command(ctx, &command)?;
    }
    Ok(())
}
