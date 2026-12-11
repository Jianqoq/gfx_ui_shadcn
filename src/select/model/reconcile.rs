//! Source Positioner reconciles values once when a previously populated registry changes size.
use super::*;
use crate::select::state::Proposal;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn reconcile_members(&self, nodes: &[Node<T>]) -> anyhow::Result<()> {
        let previous = self.0.member_count.replace(nodes.len());
        if previous == 0 || previous == nodes.len() {
            return Ok(());
        }
        let state = self.state()?;
        let generation = self.0.generation.get();
        let revision = state.value.revision();
        // Equality and callbacks run against owned snapshots, never under registry/value borrows.
        let values: Vec<_> = nodes.iter().filter_map(Node::value).collect();
        let current = state.value.get_ref().clone();
        let initial = self.0.initial_value.borrow().clone();
        let contains = |value: &T| {
            values
                .iter()
                .any(|candidate| state.matches_value(candidate, value))
        };
        let next = match current {
            SelectSelection::Single(Some(value)) if !state.is_null(&value) && !contains(&value) => {
                let fallback = initial.and_then(|initial| match initial {
                    SelectSelection::Single(value) => {
                        value.filter(|value| !state.is_null(value) && contains(value))
                    }
                    SelectSelection::Multiple(_) => None,
                });
                Some(SelectSelection::Single(fallback))
            }
            SelectSelection::Multiple(values) => {
                let kept: Vec<_> = values
                    .iter()
                    .filter(|value| contains(value))
                    .cloned()
                    .collect();
                // Base UI also checks retained projections against the old selection. A
                // directional comparison can require a proposal even when no entries were removed.
                let changed = kept.len() != values.len()
                    || kept.iter().any(|item| {
                        !values
                            .iter()
                            .any(|selected| state.matches_value(item, selected))
                    });
                changed.then_some(SelectSelection::Multiple(kept))
            }
            _ => None,
        };
        if !self.0.alive.get()
            || self.0.generation.get() != generation
            || state.value.revision() != revision
        {
            return Ok(());
        }
        if let Some(next) = next {
            let clear_index = next.is_empty();
            self.propose_value(
                &state,
                next,
                Proposal::Collection,
                &mut SelectChangeEvent::new(SelectChangeReason::None, None),
                || self.0.alive.get() && self.0.generation.get() == generation,
            )?;
            // The source clears its index even when a null/empty proposal is controlled or canceled.
            if clear_index && self.0.alive.get() && self.0.generation.get() == generation {
                self.0.selected_index.set(None);
            }
        }
        Ok(())
    }
}
