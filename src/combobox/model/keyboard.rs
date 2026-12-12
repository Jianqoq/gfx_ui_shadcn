//! Virtual focus never moves the actual editable input into an option.
use super::*;
use gfx_ui::{
    input::{Key, NamedKey},
    interaction::component_event::ActivationSource,
};

#[derive(Clone, Copy)]
pub(super) struct PendingEnter {
    generation: u64,
    query: u64,
    selection: u64,
    open: u64,
    disabled: u64,
    read_only: u64,
}

impl PendingEnter {
    fn new<T: Clone + PartialEq + 'static>(model: &Model<T>, state: &ComboboxState<T>) -> Self {
        Self {
            generation: model.generation(),
            query: state.input_value.revision(),
            selection: state.value.revision(),
            open: state.open.revision(),
            disabled: state.disabled.revision(),
            read_only: state.read_only.revision(),
        }
    }
}

pub(in crate::combobox) struct Confirmation<T: Clone + PartialEq + 'static> {
    context: ComboboxContext<T>,
    pub(in crate::combobox) option: Node<T>,
    value: Option<T>,
    highlight: u64,
    stamp: PendingEnter,
}

impl<T: Clone + PartialEq + 'static> Confirmation<T> {
    pub(super) fn is_current(&self) -> bool {
        let Ok(model) = self.context.model() else {
            return false;
        };
        let Ok(config) = model.config() else {
            return false;
        };
        let state = config.state;
        self.option.0.alive.get()
            && self.option.0.visible.get_val()
            && !self.option.disabled()
            && self.option.matches_value(&self.value)
            && model.0.active.get_val() == Some(self.option.id())
            && model.0.active.revision() == self.highlight
            && model.valid(self.stamp.generation)
            && state.available()
            && state.disabled.revision() == self.stamp.disabled
            && state.read_only.revision() == self.stamp.read_only
            && state.open.get_val()
            && state.open.revision() == self.stamp.open
            && state.value.revision() == self.stamp.selection
            && state.input_value.revision() == self.stamp.query
    }
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn confirm_option(&self, option: Node<T>, stamp: PendingEnter) {
        let confirmation = Confirmation {
            context: self.context(),
            value: option.value(),
            option,
            highlight: self.0.active.revision(),
            stamp,
        };
        self.0.keyboard_confirmation.replace(Some(confirmation));
    }

    pub fn take_keyboard_confirmation(&self) -> Option<Confirmation<T>> {
        self.0
            .keyboard_confirmation
            .take()
            .filter(Confirmation::is_current)
    }

    pub fn dispatch_keyboard_confirmation(&self, ctx: &mut BuildContext) {
        if let Some(confirmation) = self.take_keyboard_confirmation() {
            // Use the actual option's events and default action so an authored veto
            // applies equally to a pointer click and a forwarded Enter key.
            ctx.defer_keyboard_activation(confirmation.option.id(), move || {
                confirmation.is_current()
            });
        }
    }

    pub fn prepare_keyboard_targets(&self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        self.prepare(ctx)?;
        self.dispatch_keyboard_confirmation(ctx);
        Ok(())
    }

    pub fn key(&self, event: crate::text_field::TextKeyInput<'_>) -> anyhow::Result<bool> {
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
        let source = Some(ActivationSource::Keyboard);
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
                let stamp = PendingEnter::new(self, &c.state);
                if self.0.pending_navigation.get().is_some()
                    && !self.0.filtered.get_ref().is_empty()
                {
                    self.0.pending_enter.set(Some(stamp));
                    self.invalidate();
                    return Ok(true);
                }
                if let Some(node) = self.active_node() {
                    self.confirm_option(node, stamp);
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
