//! Virtual focus never moves the actual editable input into an option.
use super::*;
use gfx_ui::input::{Key, NamedKey};
#[derive(Clone, Copy)]
pub(super) struct PendingEnter {
    pub generation: u64,
    pub query: u64,
    pub selection: u64,
    pub open: u64,
    pub source: gfx_ui::interaction::component_event::ActivationSource,
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn key(
        &self,
        ctx: &BuildContext,
        event: crate::text_field::TextKeyInput<'_>,
    ) -> anyhow::Result<bool> {
        let c = self.config()?;
        // Composing Enter accepts the IME candidate. Prevent the shared input's
        // fallback from turning that same keystroke into an implicit form submission.
        if event.composing {
            return Ok(matches!(event.key, Key::Named(NamedKey::Enter)));
        }
        if !c.state.available()
            || event.modifiers.intersects(
                gfx_ui::input::ModifiersState::CONTROL
                    | gfx_ui::input::ModifiersState::ALT
                    | gfx_ui::input::ModifiersState::SHIFT
                    | gfx_ui::input::ModifiersState::SUPER,
            )
        {
            return Ok(false);
        }
        let Key::Named(key) = event.key else {
            return Ok(false);
        };
        let source = Some(gfx_ui::interaction::component_event::ActivationSource::Keyboard);
        if c.state.grid.get_val()
            && matches!(
                key,
                NamedKey::ArrowLeft
                    | NamedKey::ArrowRight
                    | NamedKey::ArrowUp
                    | NamedKey::ArrowDown
            )
        {
            return self.grid_key(&c.state, *key);
        }
        match key {
            NamedKey::ArrowDown | NamedKey::ArrowUp => {
                let last = *key == NamedKey::ArrowUp;
                if !c.state.open.get_val() {
                    if self.request_open(true, ComboboxChangeReason::Keyboard, source)? {
                        self.0.pending_navigation.set(Some(last));
                    }
                    return Ok(true);
                }
                let nodes = self.members();
                if nodes.is_empty() {
                    if !self.0.filtered.get_ref().is_empty() {
                        self.0.pending_navigation.set(Some(last));
                        self.invalidate();
                    }
                    return Ok(true);
                }
                let index = self
                    .0
                    .active
                    .get_val()
                    .and_then(|id| nodes.iter().position(|n| n.id() == id));
                let next = match index {
                    None => Some(if last { nodes.len() - 1 } else { 0 }),
                    Some(i) if last && i > 0 => Some(i - 1),
                    Some(i) if !last && i + 1 < nodes.len() => Some(i + 1),
                    Some(i) => {
                        if c.state.loop_focus.get_val() {
                            if c.state.auto_highlight.get_val() == AutoHighlight::Never {
                                None
                            } else {
                                Some(if last { nodes.len() - 1 } else { 0 })
                            }
                        } else {
                            Some(i)
                        }
                    }
                };
                self.set_active(
                    next.map(|i| nodes[i].id()),
                    ComboboxChangeReason::Keyboard,
                    source,
                )?;
                Ok(true)
            }
            NamedKey::Enter if c.state.open.get_val() => {
                if self.0.pending_navigation.get().is_some()
                    && !self.0.filtered.get_ref().is_empty()
                {
                    self.0.pending_enter.set(source.map(|source| PendingEnter {
                        generation: self.generation(),
                        query: c.state.input_value.revision(),
                        selection: c.state.value.revision(),
                        open: c.state.open.revision(),
                        source,
                    }));
                    self.invalidate();
                    return Ok(true);
                }
                if let Some(node) = self.active_node() {
                    node.choose(ctx, source)?;
                    return Ok(true);
                }
                if !c.state.inline.get_val() {
                    self.request_open(false, ComboboxChangeReason::None, source)?;
                }
                Ok(false)
            }
            NamedKey::Escape => {
                if c.state.open.get_val() {
                    self.request_open(false, ComboboxChangeReason::EscapeKey, source)?;
                    Ok(true)
                } else {
                    self.clear(ComboboxChangeReason::EscapeKey, source)?;
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }
}
