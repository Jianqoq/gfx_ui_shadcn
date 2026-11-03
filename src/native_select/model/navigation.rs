//! Native select navigation keeps the keyboard cursor independent of multiple selected options.
use super::*;
use gfx_ui::input::{Key, ModifiersState, NamedKey};
use std::time::{Duration, Instant};
#[derive(Default)]
pub(super) struct Typeahead {
    text: String,
    last: Option<Instant>,
}
impl Model {
    pub fn key(&self, key: &Key, modifiers: ModifiersState) -> anyhow::Result<()> {
        self.refresh_availability();
        if self.0.view.disabled.get_val() {
            return Ok(());
        }
        if let Key::Named(NamedKey::Escape | NamedKey::Tab) = key {
            self.0.view.open.set_if_changed(false);
            return Ok(());
        }
        // Native single-select keyboard behavior ignores selection modifiers. Multiple mode
        // alone has a distinct keyboard cursor and range/toggle selection semantics.
        if !self.0.view.multiple.get_val()
            && (modifiers.control_key() || modifiers.shift_key() || modifiers.super_key())
        {
            return Ok(());
        }
        if let Key::Named(NamedKey::Enter | NamedKey::Space) = key {
            if self.0.view.multiple.get_val() {
                if let Some(id) = self.0.cursor.get().or_else(|| {
                    self.0
                        .selection
                        .borrow()
                        .index()
                        .map(|i| self.0.selection.borrow().options[i].key)
                }) {
                    self.choose(id, modifiers.control_key(), modifiers.shift_key())?;
                }
            } else {
                self.toggle_open();
            }
            return Ok(());
        }
        let target = {
            let s = self.0.selection.borrow();
            let available: Vec<_> = s
                .options
                .iter()
                .enumerate()
                .filter(|(_, o)| !o.disabled() && !o.hidden)
                .map(|(i, _)| i)
                .collect();
            let current = if s.multiple {
                self.0
                    .cursor
                    .get()
                    .and_then(|id| s.options.iter().position(|o| o.key == id))
                    .or_else(|| s.index())
            } else {
                s.index()
            };
            let next = match key {
                Key::Named(NamedKey::ArrowDown | NamedKey::ArrowRight) => available
                    .iter()
                    .copied()
                    .find(|i| current.is_none_or(|c| *i > c))
                    .or_else(|| available.last().copied()),
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowLeft) => available
                    .iter()
                    .copied()
                    .rev()
                    .find(|i| current.is_none_or(|c| *i < c))
                    .or_else(|| available.first().copied()),
                Key::Named(NamedKey::Home | NamedKey::PageUp) => available.first().copied(),
                Key::Named(NamedKey::End | NamedKey::PageDown) => available.last().copied(),
                Key::Character(text)
                    if !modifiers.control_key()
                        && !modifiers.alt_key()
                        && !modifiers.super_key() =>
                {
                    let now = Instant::now();
                    let mut typing = self.0.typing.borrow_mut();
                    if typing
                        .last
                        .is_some_and(|last| now.duration_since(last) > Duration::from_secs(1))
                    {
                        typing.text.clear();
                    }
                    typing.last = Some(now);
                    let key = text.to_lowercase();
                    let repeated =
                        !typing.text.is_empty() && typing.text.chars().all(|c| key.starts_with(c));
                    if repeated {
                        typing.text = key;
                    } else {
                        typing.text.push_str(&key);
                    }
                    let start = current.map_or(0, |i| i + 1);
                    (0..s.options.len())
                        .map(|n| (start + n) % s.options.len())
                        .find(|&i| {
                            // Native typeahead considers hidden options; arrows and physical
                            // activation still require visible options. Both reject disabled ones.
                            !s.options[i].disabled()
                                && s.options[i]
                                    .display()
                                    .to_lowercase()
                                    .starts_with(&typing.text)
                        })
                }
                _ => None,
            };
            next.filter(|i| {
                Some(*i) != current
                    || !matches!(
                        key,
                        Key::Named(
                            NamedKey::ArrowUp
                                | NamedKey::ArrowDown
                                | NamedKey::ArrowLeft
                                | NamedKey::ArrowRight
                        )
                    )
            })
            .map(|i| s.options[i].key)
        };
        if let Some(id) = target {
            if self.0.view.multiple.get_val() && modifiers.control_key() && !modifiers.shift_key() {
                self.0.cursor.set(Some(id));
                self.invalidate();
            } else {
                self.commit(
                    id,
                    false,
                    modifiers.shift_key(),
                    matches!(key, Key::Character(_)),
                )?;
            }
        }
        Ok(())
    }
}
