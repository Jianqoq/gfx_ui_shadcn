//! Pinned typeahead matching and session boundaries, independent of arrow navigation.
use super::*;
pub(super) use crate::typeahead::Typeahead;
use gfx_ui::input::{Key, ModifiersState, NamedKey};
use std::time::{Duration, Instant};
impl<T: Clone + PartialEq + 'static> Model<T> {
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
        self.sync_value_index(&nodes, &state);
        let selected = self.0.selected_index.get();
        self.0
            .typing
            .borrow_mut()
            .sync(state.open.get_val(), selected);
        let current = selected.or(self.0.active_slot.get());
        let found = self.0.typing.borrow_mut().find(&labels, key, current, now);
        if let Some(node) = found.map(|i| nodes[i].clone()) {
            if state.open.get_val() {
                self.activate(node.id(), true);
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
        let c = character(key, modifiers, true)?;
        if c != ' ' {
            return Some(c);
        }
        let state = self.state().ok()?;
        let nodes = self.members();
        self.sync_value_index(&nodes, &state);
        self.sync_typing(&state);
        let session = self.0.typing.borrow();
        let typing = !session.buffer.is_empty()
            && session
                .last
                .is_some_and(|last| last.elapsed() < Duration::from_millis(750));
        character(key, modifiers, typing)
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn sync_typing(&self, state: &SelectState<T>) {
        self.0
            .typing
            .borrow_mut()
            .sync(state.open.get_val(), self.0.selected_index.get());
    }
    pub fn reset_typing(&self) {
        self.0.typing.replace(Typeahead::default());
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
