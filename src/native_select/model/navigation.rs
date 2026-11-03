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
            let available = s
                .options
                .iter()
                .enumerate()
                .filter(|(_, o)| !o.disabled() && !o.hidden)
                .map(|(i, _)| i);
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
                Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) if s.multiple => None,
                Key::Named(NamedKey::ArrowDown | NamedKey::ArrowRight) => available
                    .clone()
                    .find(|i| current.is_none_or(|c| *i > c))
                    .or_else(|| available.clone().next_back()),
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowLeft) => available
                    .clone()
                    .rev()
                    .find(|i| current.is_none_or(|c| *i < c))
                    .or_else(|| available.clone().next()),
                Key::Named(NamedKey::Home) => available.clone().next(),
                Key::Named(NamedKey::End) => available.clone().next_back(),
                Key::Named(NamedKey::PageDown | NamedKey::PageUp) => {
                    let forward = matches!(key, Key::Named(NamedKey::PageDown));
                    self.page_target(&s, current, forward)
                }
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
            self.request_reveal(Some(id));
            if self.0.view.multiple.get_val() && modifiers.control_key() && !modifiers.shift_key() {
                self.0.cursor.set(Some(id));
                self.0.redraw.set(true);
            } else {
                self.commit(
                    id,
                    false,
                    modifiers.shift_key(),
                    matches!(key, Key::Character(_)),
                )?;
            }
        } else if self.0.view.multiple.get_val() && modifiers.is_empty() {
            // At a listbox boundary HTML leaves arrows to the default scroll handler. This
            // moves the existing viewport (including padding), without reselecting any option.
            let delta = match key {
                Key::Named(NamedKey::ArrowDown) => super::super::scroll::LINE_STEP,
                Key::Named(NamedKey::ArrowUp) => -super::super::scroll::LINE_STEP,
                _ => 0.,
            };
            self.scroll().move_by(delta)?;
        }
        Ok(())
    }
    fn page_target(
        &self,
        selection: &Selection<ElementId>,
        current: Option<usize>,
        forward: bool,
    ) -> Option<usize> {
        let indices = self.0.list_indices.borrow();
        let start = current
            .and_then(|i| indices.get(&selection.options[i].key))
            .map(|i| *i as i64)
            .unwrap_or(if forward { -1 } else { indices.len() as i64 });
        // No HTML size is forwarded by the source: listboxes use four rows, retaining one for context.
        let target = start + if forward { 3 } else { -3 };
        let edge = if selection.multiple {
            if forward { 0 } else { indices.len() as i64 - 1 }
        } else {
            start
        };
        let candidates = selection
            .options
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.disabled() && !o.hidden)
            .map(|(i, o)| (i, indices[&o.key] as i64));
        if forward {
            let mut candidates = candidates.filter(|(_, at)| *at > edge);
            let mut last = None;
            for (i, at) in candidates.by_ref() {
                last = Some(i);
                if at >= target {
                    break;
                }
            }
            last
        } else {
            let mut candidates = candidates.rev().filter(|(_, at)| *at < edge);
            let mut last = None;
            for (i, at) in candidates.by_ref() {
                last = Some(i);
                if at <= target {
                    break;
                }
            }
            last
        }
    }
}
