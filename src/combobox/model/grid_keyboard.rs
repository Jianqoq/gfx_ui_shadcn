//! Base's editable grid keeps virtual focus in the input while moving among option cells.
use super::{AutoHighlight, ComboboxChangeReason, ComboboxState, Model, Node};
use crate::direction::Direction;
use gfx_ui::{input::NamedKey, interaction::component_event::ActivationSource};

#[cfg(test)]
mod tests;

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn grid_key(&self, state: &ComboboxState<T>, key: NamedKey) -> anyhow::Result<bool> {
        if !state.open.get_val() {
            return Ok(false);
        }
        let horizontal = matches!(key, NamedKey::ArrowLeft | NamedKey::ArrowRight);
        let active = self.0.active.get_val();
        if horizontal && active.is_none() {
            return Ok(false);
        }
        let nodes = self.members();
        if nodes.is_empty() {
            if !horizontal && !self.0.filtered.get_ref().is_empty() {
                self.0
                    .pending_navigation
                    .set(Some(key == NamedKey::ArrowUp));
                self.invalidate();
            }
            return Ok(true);
        }

        let index = active.and_then(|id| nodes.iter().position(|node| node.id() == id));
        let looping = state.loop_focus.get_val();
        let last = nodes.len() - 1;
        let reason = ComboboxChangeReason::Keyboard;
        let source = Some(ActivationSource::Keyboard);
        let next = if horizontal {
            let Some(index) = index else {
                return Ok(false);
            };
            // Source dispatches the grid's current cell before the horizontal list move.
            // A callback can synchronously replace the combobox or its available options.
            let epoch = self.0.epoch.get();
            self.publish_active(active, reason, source, true)?;
            if !self.0.alive.get() || self.0.epoch.get() != epoch {
                return Ok(true);
            }
            let rtl = self.0.direction.source().get_val() == Direction::Rtl;
            let forward = (key == NamedKey::ArrowRight) != rtl;
            let escape = state.auto_highlight.get_val() == AutoHighlight::Never;
            horizontal_target(index, last, forward, looping, escape)
        } else {
            let up = key == NamedKey::ArrowUp;
            Some(index.map_or(if up { last } else { 0 }, |index| {
                vertical_target(&nodes, index, up, looping)
            }))
        };
        self.publish_active(next.map(|index| nodes[index].id()), reason, source, true)?;
        Ok(true)
    }
}

fn horizontal_target(
    index: usize,
    last: usize,
    forward: bool,
    looping: bool,
    escape: bool,
) -> Option<usize> {
    let neighbor = if forward {
        index.checked_add(1).filter(|&next| next <= last)
    } else {
        index.checked_sub(1)
    };
    neighbor.or_else(|| {
        if looping {
            (!escape).then_some(if forward { 0 } else { last })
        } else {
            Some(index)
        }
    })
}

fn vertical_target<T: Clone + PartialEq + 'static>(
    nodes: &[Node<T>],
    index: usize,
    up: bool,
    looping: bool,
) -> usize {
    const DEFAULT_COLUMNS: usize = 2;
    let last = nodes.len() - 1;
    let mut rows = Vec::new();
    let mut authored = false;
    let mut start = 0;
    for row in nodes.chunk_by(|left, right| left.row() == right.row()) {
        authored |= row[0].row().is_some();
        rows.push(start..start + row.len());
        start += row.len();
    }
    let columns = if authored {
        rows.iter()
            .map(|row| row.len())
            .max()
            .unwrap_or(DEFAULT_COLUMNS)
    } else {
        DEFAULT_COLUMNS
    };
    if authored && rows.iter().any(|row| row.len() != DEFAULT_COLUMNS) {
        let current = rows.partition_point(|row| row.end <= index);
        let next = if up {
            current
                .checked_sub(1)
                .or_else(|| looping.then_some(rows.len() - 1))
        } else if current + 1 < rows.len() {
            Some(current + 1)
        } else {
            looping.then_some(0)
        };
        if let Some(next) = next {
            let column = index - rows[current].start;
            return rows[next].start + column.min(rows[next].len() - 1);
        }
    }
    let column = index % columns;
    let neighbor = if up {
        index.checked_sub(columns).or_else(|| {
            if !looping {
                return None;
            }
            let target = last - last % columns + column;
            if target <= last {
                Some(target)
            } else {
                target.checked_sub(columns)
            }
        })
    } else if index + columns <= last {
        Some(index + columns)
    } else {
        looping.then_some(column)
    };
    neighbor.unwrap_or(index)
}
