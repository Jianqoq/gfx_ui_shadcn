//! Cancelable user proposals and uncancelable automatic consistency changes.
use super::*;
use gfx_ui::interaction::component_event::ActivationSource;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn fallback(&self) -> anyhow::Result<()> {
        let state = self.state()?;
        if state.controlled {
            return Ok(());
        }
        let tabs: Vec<_> = self
            .members()
            .into_iter()
            .filter(|n| n.kind() == Kind::Tab)
            .collect();
        let value = state.value.get_ref().clone();
        if tabs.is_empty() {
            if self.0.did_register.get() && value.is_some() {
                self.automatic(None, TabsChangeReason::Missing)?;
            }
            return Ok(());
        }
        self.0.did_register.set(true);
        let selected = tabs.iter().find(|n| n.matches(value.as_ref()));
        let disabled = selected.is_some_and(|n| n.disabled());
        if !disabled && value == state.initial {
            self.0.honor_disabled.set(false);
        }
        if self.0.honor_disabled.get() && disabled && value == state.initial {
            return Ok(());
        }
        let initial = self.0.initial_notify.get();
        let missing = value.is_some() && selected.is_none();
        if disabled || missing || (initial && value.is_none()) {
            let next = tabs.iter().find(|n| !n.disabled()).and_then(Node::value);
            // automatic() has no representable numeric-zero sentinel for arbitrary T. It
            // still owes the source's Initial notification when every member is disabled.
            if value != next || (initial && state.initial.is_none()) {
                self.automatic(
                    next,
                    if initial {
                        TabsChangeReason::Initial
                    } else if disabled {
                        TabsChangeReason::Disabled
                    } else {
                        TabsChangeReason::Missing
                    },
                )?;
            } else {
                self.0.initial_notify.set(false);
            }
        } else if initial && selected.is_some() {
            let generation = self.0.generation.get();
            self.notify(
                value.as_ref(),
                TabsChangeEvent::new(
                    TabsChangeReason::Initial,
                    TabsActivationDirection::None,
                    None,
                    None,
                ),
            )?;
            if self.0.alive.get() && self.0.generation.get() == generation {
                self.0.initial_notify.set(false);
            }
        }
        Ok(())
    }
    fn automatic(&self, next: Option<T>, reason: TabsChangeReason) -> anyhow::Result<()> {
        // Source consistency fallbacks commit before notification and cannot be vetoed, even by error.
        let generation = self.0.generation.get();
        self.state()?.value.set_if_changed(next.clone());
        if !self.0.alive.get() || self.0.generation.get() != generation {
            return Ok(());
        }
        self.notify(
            next.as_ref(),
            TabsChangeEvent::new(reason, TabsActivationDirection::None, None, None),
        )?;
        if self.0.alive.get() && self.0.generation.get() == generation {
            self.0.initial_notify.set(false);
        }
        Ok(())
    }
    fn notify(&self, next: Option<&T>, mut event: TabsChangeEvent) -> anyhow::Result<bool> {
        let callback = self
            .0
            .config
            .borrow()
            .as_ref()
            .and_then(|c| c.events.on_value_change.clone());
        if let Some(f) = callback {
            f(next, &mut event)?;
        }
        Ok(!event.is_canceled())
    }
    pub fn request(
        &self,
        node: &Node<T>,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        if !node.alive() || node.disabled() || !self.0.alive.get() {
            return Ok(false);
        }
        let state = self.state()?;
        let Some(next) = node.value() else {
            return Ok(false);
        };
        if state.value.get_ref().as_ref() == Some(&next) {
            return Ok(false);
        }
        let generation = self.0.generation.get();
        let revision = state.value.revision();
        let value = state.value.get_ref().clone();
        let members = self.members();
        if !members.iter().any(|n| n.id() == node.id()) {
            return Ok(false);
        }
        let previous = members
            .iter()
            .find(|n| n.kind() == Kind::Tab && n.matches(value.as_ref()))
            .and_then(Node::position);
        let position = node.position();
        let direction = match (previous, position, state.orientation.get_val()) {
            (Some((x, _)), Some((next, _)), TabsOrientation::Horizontal) if next < x => {
                TabsActivationDirection::Left
            }
            (Some((x, _)), Some((next, _)), TabsOrientation::Horizontal) if next > x => {
                TabsActivationDirection::Right
            }
            (Some((_, y)), Some((_, next)), TabsOrientation::Vertical) if next < y => {
                TabsActivationDirection::Up
            }
            (Some((_, y)), Some((_, next)), TabsOrientation::Vertical) if next > y => {
                TabsActivationDirection::Down
            }
            _ => TabsActivationDirection::None,
        };
        let accepted = self.notify(
            Some(&next),
            TabsChangeEvent::new(TabsChangeReason::None, direction, Some(node.id()), source),
        )?;
        if !accepted
            || !self.0.alive.get()
            || self.0.generation.get() != generation
            || !node.alive()
            || node.disabled()
        {
            return Ok(false);
        }
        if !state.controlled && state.value.revision() == revision {
            state.value.set_if_changed(Some(next));
        }
        self.invalidate();
        Ok(true)
    }
}
