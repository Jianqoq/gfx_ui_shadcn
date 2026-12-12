//! Native select navigation keeps the keyboard cursor independent of multiple selected options.
use super::*;
use gfx_ui::input::{Key, ModifiersState, NamedKey};
use std::time::{Duration, Instant};
#[derive(Default)]
pub(super) struct Typeahead {
    text: String,
    last: Option<Instant>,
}
impl Typeahead {
    fn active(&self) -> bool {
        !self.text.is_empty()
            && self
                .last
                .is_some_and(|last| last.elapsed() <= Duration::from_secs(1))
    }
    pub fn clear(&mut self) {
        self.text.clear();
        self.last = None;
    }
}
impl Model {
    pub fn blur(&self) -> anyhow::Result<()> {
        self.0.view.focused.set_if_changed(false);
        self.clear_notification_selection();
        self.0.typing.borrow_mut().clear();
        self.dismiss_popup()
    }
    pub fn key(&self, key: &Key, modifiers: ModifiersState) -> anyhow::Result<()> {
        self.refresh_availability();
        if self.0.view.disabled.get_val() {
            return Ok(());
        }
        let multiple = self.0.view.multiple.get_val();
        let open = self.0.view.open.get_val();
        let search_space = !open
            && !multiple
            && matches!(key, Key::Named(NamedKey::Space))
            && self.0.typing.borrow().active();
        let typing_text = match key {
            Key::Character(text) => Some(text.as_str()),
            Key::Named(NamedKey::Space) if search_space => Some(" "),
            _ => None,
        };
        if open {
            match key {
                Key::Named(NamedKey::Escape) => return self.dismiss_popup(),
                Key::Named(NamedKey::Tab | NamedKey::Enter) => return self.accept_popup(),
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) if modifiers.alt_key() => {
                    return self.dismiss_popup();
                }
                Key::Named(NamedKey::Space | NamedKey::F4) => return Ok(()),
                _ => {}
            }
        } else {
            if matches!(key, Key::Named(NamedKey::Escape | NamedKey::Tab)) {
                return Ok(());
            }
            if !multiple {
                if modifiers.control_key() || modifiers.super_key() {
                    return Ok(());
                }
                let opening = matches!(key, Key::Named(NamedKey::Enter | NamedKey::Space))
                    && !modifiers.alt_key()
                    && !search_space
                    || matches!(key, Key::Named(NamedKey::F4)) && !modifiers.alt_key()
                    || matches!(key, Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown))
                        && modifiers.alt_key();
                if opening {
                    return self.toggle_open();
                }
                if modifiers.shift_key() && matches!(key, Key::Named(_)) && !search_space {
                    return Ok(());
                }
            }
            if multiple {
                match key {
                    Key::Character(c)
                        if modifiers == ModifiersState::CONTROL && c.eq_ignore_ascii_case("a") =>
                    {
                        return self.select_all();
                    }
                    Key::Named(NamedKey::Enter) => return Ok(()),
                    Key::Named(NamedKey::Space) => {
                        let listbox = &self.0.listbox;
                        if modifiers.control_key() || listbox.toggle_on_space.get() {
                            let id = listbox.cursor.get().or_else(|| {
                                let s = self.0.selection.borrow();
                                s.index().map(|i| s.options[i].key)
                            });
                            if let Some(id) = id {
                                return self.commit(
                                    Some(id),
                                    true,
                                    false,
                                    super::transaction::CommitSource::Space,
                                );
                            }
                        }
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }
        let target = {
            let s = self.0.selection.borrow();
            let available = s
                .options
                .iter()
                .enumerate()
                .filter(|(_, o)| !o.disabled() && !o.hidden)
                .map(|(i, _)| i);
            let current = if open {
                self.0
                    .popup
                    .active
                    .get_val()
                    .and_then(|id| s.options.iter().position(|o| o.key == id))
            } else if s.multiple {
                self.0
                    .listbox
                    .cursor
                    .get()
                    .and_then(|id| s.options.iter().position(|o| o.key == id))
                    .or_else(|| s.index())
            } else {
                s.index()
            };
            let next = match key {
                Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) if s.multiple || open => {
                    None
                }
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
                    let step = if open {
                        super::super::POPUP_ROWS - 1
                    } else {
                        3
                    };
                    self.page_target(&s, current, forward, step)
                }
                _ if typing_text.is_some()
                    && !modifiers.control_key()
                    && !modifiers.alt_key()
                    && !modifiers.super_key() =>
                {
                    let now = Instant::now();
                    // The owner and the native popup are separate search sessions. Opening or
                    // closing the popup must not reset a still-active owner prefix.
                    let mut typing = if open {
                        self.0.popup.typing.borrow_mut()
                    } else {
                        self.0.typing.borrow_mut()
                    };
                    let text = typing_text.unwrap();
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
            // Ctrl navigation moves the cursor independently. Releasing Ctrl does not
            // end this mode, but the next ordinary navigation does. Typeahead is separate.
            if multiple && typing_text.is_none() {
                self.0.listbox.toggle_on_space.set(modifiers.control_key());
            }
            if open {
                self.preview_option(id);
            } else if multiple && modifiers.control_key() && !modifiers.shift_key() {
                self.remember_notification_selection();
                self.0.listbox.ensure_anchor(&self.0.selection.borrow(), id);
                self.0.listbox.cursor.set(Some(id));
            } else {
                self.commit(
                    Some(id),
                    false,
                    modifiers.shift_key(),
                    if matches!(key, Key::Character(_)) {
                        super::transaction::CommitSource::Typeahead
                    } else {
                        super::transaction::CommitSource::User
                    },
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
        step: i64,
    ) -> Option<usize> {
        let indices = self.0.list_indices.borrow();
        let start = current
            .and_then(|i| indices.get(&selection.options[i].key))
            .map(|i| *i as i64)
            .unwrap_or(if forward { -1 } else { indices.len() as i64 });
        // Native owner listboxes have four rows; Chromium's separate popup has twenty.
        let target = start + if forward { step } else { -step };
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

#[cfg(test)]
mod tests;
