//! Chip navigation uses rendered order; value removal remains owned by the Root transaction.
use super::super::ComboboxChangeReason;
use super::context::{ComboboxChipsContext, Entry};
use crate::{direction::Direction, text_field::TextKeyInput};
use gfx_ui::{
    ids::ElementId,
    input::{Key, ModifiersState, NamedKey},
    interaction::component_event::ActivationSource,
};
impl<T: Clone + PartialEq + 'static> ComboboxChipsContext<T> {
    pub(super) fn key_input(
        &self,
        origin: ElementId,
        event: &TextKeyInput<'_>,
        direction: Direction,
    ) -> anyhow::Result<bool> {
        let inner = self.inner()?;
        let root = inner.root()?.model()?;
        let state = root.config()?.state;
        if !state.available() || event.composing || !event.modifiers.is_empty() {
            return Ok(false);
        }
        let Key::Named(key) = event.key else {
            inner.highlighted.set(None);
            return Ok(false);
        };
        let previous = if direction == Direction::Rtl {
            NamedKey::ArrowRight
        } else {
            NamedKey::ArrowLeft
        };
        let next = if direction == Direction::Rtl {
            NamedKey::ArrowLeft
        } else {
            NamedKey::ArrowRight
        };
        let count = inner.order.borrow().len();
        let selected = state.value.get_ref().values().len();
        let source = Some(ActivationSource::Keyboard);
        if let Some(index) = inner.highlighted.get() {
            if *key == previous {
                self.focus(origin, index.checked_sub(1))?;
                return Ok(true);
            }
            if *key == next {
                self.focus(origin, (index + 1 < count).then_some(index + 1))?;
                return Ok(true);
            }
            if matches!(key, NamedKey::Backspace | NamedKey::Delete) {
                let generation = inner.generation();
                let root_generation = root.generation();
                root.remove_at(index, ComboboxChangeReason::None, source)?;
                // Application callbacks can retire/reconfigure Root independently of Chips.
                if inner.is_current(generation) && root.valid(root_generation) {
                    self.focus(
                        origin,
                        if index >= selected.saturating_sub(1) {
                            selected.checked_sub(2)
                        } else {
                            Some(index)
                        },
                    )?;
                }
                return Ok(true);
            }
        } else {
            let start = event
                .selection
                .anchor()
                .into_iter()
                .chain(event.selection.active())
                .min_by_key(|cursor| (cursor.line, cursor.index));
            let at_start = start.is_none_or(|cursor| cursor.line == 0 && cursor.index == 0);
            if *key == previous && at_start && selected > 0 {
                self.focus(origin, count.checked_sub(1))?;
                return Ok(true);
            }
            if *key == NamedKey::Backspace && event.value.is_empty() && selected > 0 {
                root.remove_at(
                    count.checked_sub(1).unwrap_or(selected - 1),
                    ComboboxChangeReason::None,
                    source,
                )?;
                return Ok(true);
            }
        }
        inner.highlighted.set(None);
        Ok(false)
    }
    pub(super) fn key_chip(
        &self,
        entry: &Entry,
        key: &Key,
        modifiers: ModifiersState,
        direction: Direction,
    ) -> anyhow::Result<bool> {
        if !entry.alive.get() {
            return Ok(false);
        }
        let inner = self.inner()?;
        let root = inner.root()?.model()?;
        let state = root.config()?.state;
        if !state.available() {
            return Ok(false);
        }
        let Some(index) = inner.order.borrow().iter().position(|id| *id == entry.id) else {
            return Ok(false);
        };
        let count = inner.order.borrow().len();
        let selected = state.value.get_ref().values().len();
        let previous = if direction == Direction::Rtl {
            NamedKey::ArrowRight
        } else {
            NamedKey::ArrowLeft
        };
        let next = if direction == Direction::Rtl {
            NamedKey::ArrowLeft
        } else {
            NamedKey::ArrowRight
        };
        match key {
            Key::Named(key) if *key == previous => self.focus(entry.id, index.checked_sub(1))?,
            Key::Named(key) if *key == next => {
                self.focus(entry.id, (index + 1 < count).then_some(index + 1))?
            }
            Key::Named(NamedKey::Backspace | NamedKey::Delete) => {
                let generation = inner.generation();
                let root_generation = root.generation();
                root.remove_at(
                    index,
                    ComboboxChangeReason::None,
                    Some(ActivationSource::Keyboard),
                )?;
                // Application callbacks can retire/reconfigure Root independently of Chips.
                if inner.is_current(generation) && root.valid(root_generation) {
                    self.focus(
                        entry.id,
                        if index >= selected.saturating_sub(1) {
                            selected.checked_sub(2)
                        } else {
                            Some(index)
                        },
                    )?;
                }
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => self.focus(entry.id, None)?,
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) => {
                let root_generation = root.generation();
                let generation = inner.generation();
                root.request_open(
                    true,
                    ComboboxChangeReason::Keyboard,
                    Some(ActivationSource::Keyboard),
                )?;
                if root.valid(root_generation) && inner.is_current(generation) && entry.alive.get()
                {
                    self.focus(entry.id, None)?;
                }
            }
            Key::Character(text)
                if text.encode_utf16().count() == 1
                    && !modifiers.intersects(
                        ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER,
                    ) =>
            {
                self.focus(entry.id, None)?;
                return Ok(false);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
