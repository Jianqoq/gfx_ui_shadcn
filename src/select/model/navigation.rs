//! Match the pinned useListNavigation/useTypeahead policies, independently of selection commits.
use super::*;
use gfx_ui::input::{Key, ModifiersState, NamedKey};
use std::time::{Duration, Instant};
#[derive(Default)]
pub(super) struct Typeahead {
    buffer: String,
    last: Option<Instant>,
    previous: Option<usize>,
    matched: Option<usize>,
}
impl Typeahead {
    fn find(
        &mut self,
        labels: &[(String, bool)],
        key: char,
        selected: Option<usize>,
        now: Instant,
    ) -> Option<usize> {
        if self
            .last
            .is_some_and(|last| now.duration_since(last) >= Duration::from_millis(750))
        {
            self.buffer.clear()
        }
        let new = self.buffer.is_empty();
        if new {
            self.previous = selected;
        }
        let rapid = labels
            .iter()
            .filter(|(label, disabled)| !*disabled && !label.is_empty())
            .all(|(text, _)| {
                let lower = text.to_lowercase();
                let mut chars = lower.chars();
                chars.next() != chars.next()
            });
        if rapid && self.buffer == key.to_string() {
            self.buffer.clear();
            self.previous = self.matched;
        }
        self.buffer.push(key);
        self.last = Some(now);
        let start = if new { selected } else { self.previous }.map_or(0, |n| n + 1);
        let needle = self.buffer.to_lowercase();
        let found = (0..labels.len())
            .map(|i| (start + i) % labels.len())
            .find(|i| !labels[*i].1 && labels[*i].0.to_lowercase().starts_with(&needle));
        if let Some(index) = found {
            self.matched = Some(index)
        } else if key != ' ' {
            self.buffer.clear()
        }
        found
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn navigate_trigger(&self, key: NamedKey) -> anyhow::Result<Option<ElementId>> {
        let state = self.state()?;
        if !state.available() {
            return Ok(None);
        }
        if state.open.get_val() {
            return Ok(self.target(self.active().get_val(), key));
        }
        // The reference hook only opens on main-axis arrows. Home/End belong to the open list.
        if !matches!(key, NamedKey::ArrowUp | NamedKey::ArrowDown) {
            return Ok(None);
        }
        let generation = self.0.generation.get();
        if self.request_open(
            true,
            SelectChangeReason::ListNavigation,
            Some(ActivationSource::Keyboard),
        )? && self.0.generation.get() == generation
        {
            self.0.opening_last.set(key == NamedKey::ArrowUp);
        }
        Ok(None)
    }
    pub fn initial_target(&self, last: bool) -> Option<ElementId> {
        let nodes = self.members();
        let state = self.state().ok()?;
        let value = state.value.get_ref().values().last().cloned();
        value
            .as_ref()
            .and_then(|v| nodes.iter().find(|n| n.matches(v, &state)))
            .or_else(|| if last { nodes.last() } else { nodes.first() })
            .map(Node::id)
    }
    pub fn target(&self, current: Option<ElementId>, key: NamedKey) -> Option<ElementId> {
        let nodes = self.members();
        if nodes.is_empty() {
            return None;
        }
        let at = current.and_then(|id| nodes.iter().position(|n| n.id() == id));
        let i = match key {
            NamedKey::Home => 0,
            NamedKey::End => nodes.len() - 1,
            NamedKey::ArrowDown => at.map_or(0, |n| (n + 1).min(nodes.len() - 1)),
            NamedKey::ArrowUp => at.map_or(nodes.len() - 1, |n| n.saturating_sub(1)),
            _ => return None,
        };
        Some(nodes[i].id())
    }
    pub fn typeahead(&self, key: char) -> anyhow::Result<Option<ElementId>> {
        self.typeahead_at(key, Instant::now())
    }
    pub(super) fn typeahead_at(
        &self,
        key: char,
        now: Instant,
    ) -> anyhow::Result<Option<ElementId>> {
        let state = self.state()?;
        if !state.available() || (!state.open.get_val() && state.value.get_ref().multiple()) {
            return Ok(None);
        }
        let nodes = self.members();
        let labels = nodes
            .iter()
            .map(|n| (n.label(), n.disabled()))
            .collect::<Vec<_>>();
        let selected = state
            .value
            .get_ref()
            .values()
            .last()
            .and_then(|v| nodes.iter().position(|n| n.matches(v, &state)))
            .or_else(|| {
                nodes
                    .iter()
                    .position(|n| Some(n.id()) == self.0.active.get_val())
            });
        let found = self.0.typing.borrow_mut().find(&labels, key, selected, now);
        if let Some(node) = found.map(|i| nodes[i].clone()) {
            if state.open.get_val() {
                self.highlight(&node);
                Ok(Some(node.id()))
            } else {
                self.choose(&node, SelectChangeReason::None, None)?;
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }
}

fn character(key: &Key, modifiers: ModifiersState, typing: bool) -> Option<char> {
    if modifiers.control_key() || modifiers.alt_key() || modifiers.super_key() {
        return None;
    }
    match key {
        Key::Character(text) if text.encode_utf16().count() == 1 => {
            let c = text.chars().next()?;
            (c != ' ' || typing).then_some(c)
        }
        Key::Named(NamedKey::Space) if typing => Some(' '),
        _ => None,
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn character(&self, key: &Key, modifiers: ModifiersState) -> Option<char> {
        let session = self.0.typing.borrow();
        let typing = !session.buffer.is_empty()
            && session
                .last
                .is_some_and(|last| last.elapsed() < Duration::from_millis(750));
        character(key, modifiers, typing)
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn active(&self) -> StateCell<Option<ElementId>> {
        self.0.active.clone()
    }
    pub fn highlight(&self, node: &Node<T>) {
        if node.alive() && self.0.view.open.get_val() {
            self.0.active.set_if_changed(Some(node.id()));
            self.invalidate()
        }
    }
    pub fn entry_target(&self) -> Option<ElementId> {
        self.active()
            .get_val()
            .or_else(|| self.initial_target(self.0.opening_last.get()))
    }
    pub fn clear_highlight(&self) {
        if self.0.active.get_val().is_some() {
            self.0.active.set(None);
            self.invalidate();
        }
    }
    pub fn reset_typing(&self) {
        self.0.typing.replace(navigation::Typeahead::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn double_letter_labels_and_disabled_labels_preserve_the_source_rapid_cycle_policy() {
        let now = Instant::now();
        let mut t = Typeahead::default();
        let labels = vec![
            ("Apple".into(), false),
            ("Aaron".into(), true),
            ("Apricot".into(), false),
        ];
        assert_eq!(t.find(&labels, 'a', None, now), Some(0));
        assert_eq!(
            t.find(&labels, 'a', Some(0), now + Duration::from_millis(100)),
            Some(2)
        );
        let mut t = Typeahead::default();
        let labels = vec![("Aaron".into(), false), ("Apple".into(), false)];
        assert_eq!(t.find(&labels, 'a', None, now), Some(0));
        assert_eq!(
            t.find(&labels, 'a', Some(0), now + Duration::from_millis(100)),
            Some(0)
        );
        assert_eq!(
            t.find(&labels, 'a', Some(0), now + Duration::from_secs(1)),
            Some(1)
        );
    }
    #[test]
    fn typeahead_character_length_matches_the_source_utf16_key_contract() {
        assert_eq!(
            character(&Key::Character("🥝".into()), ModifiersState::empty(), false),
            None
        );
        assert_eq!(
            character(&Key::Character("é".into()), ModifiersState::empty(), false),
            Some('é')
        );
    }
    #[test]
    fn empty_labels_do_not_block_rapid_character_cycling() {
        let now = Instant::now();
        let mut t = Typeahead::default();
        let labels = vec![
            (String::new(), false),
            ("Apple".into(), false),
            ("Apricot".into(), false),
        ];
        assert_eq!(t.find(&labels, 'a', None, now), Some(1));
        assert_eq!(
            t.find(&labels, 'a', Some(1), now + Duration::from_millis(100)),
            Some(2)
        );
    }
    #[test]
    fn modifier_shortcuts_never_typeahead_and_space_continues_only_an_active_session() {
        for modifiers in [
            ModifiersState::CONTROL,
            ModifiersState::ALT,
            ModifiersState::SUPER,
        ] {
            assert_eq!(
                character(&Key::Character("b".into()), modifiers, true),
                None
            );
        }
        assert_eq!(
            character(&Key::Character("B".into()), ModifiersState::SHIFT, false),
            Some('B')
        );
        assert_eq!(
            character(&Key::Named(NamedKey::Space), ModifiersState::empty(), false),
            None
        );
        assert_eq!(
            character(&Key::Named(NamedKey::Space), ModifiersState::empty(), true),
            Some(' ')
        );
    }
}
