//! Keyboard direction and remembered focus are independent of value transactions.
use super::*;
use crate::direction::Direction;
use gfx_ui::input::NamedKey;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn focus(&self, node: &Node<T>) {
        if !node.alive() || !self.0.alive.get() {
            return;
        }
        self.0.focused.set(Some(node.id()));
        let index = self
            .members()
            .iter()
            .filter(|n| n.kind() == Kind::Tab)
            .position(|n| n.id() == node.id());
        if let Some(index) = index {
            self.0.highlighted.set(Some(index));
        }
        self.invalidate();
    }
    pub fn blur(&self, node: &Node<T>) {
        if self.0.focused.get() == Some(node.id()) {
            self.0.focused.set(None);
            self.invalidate();
        }
    }
    pub fn target(&self, node: &Node<T>, key: NamedKey, list: &TabsListState) -> Option<ElementId> {
        let orientation = self.state().ok()?.orientation.get_val();
        let rtl = list
            .direction
            .as_ref()
            .is_some_and(|d| d.get_val() == Direction::Rtl);
        let step = match (orientation, key) {
            (_, NamedKey::Home) => 0,
            (_, NamedKey::End) => 0,
            (TabsOrientation::Horizontal, NamedKey::ArrowRight) => {
                if rtl {
                    -1
                } else {
                    1
                }
            }
            (TabsOrientation::Horizontal, NamedKey::ArrowLeft) => {
                if rtl {
                    1
                } else {
                    -1
                }
            }
            (TabsOrientation::Vertical, NamedKey::ArrowDown) => 1,
            (TabsOrientation::Vertical, NamedKey::ArrowUp) => -1,
            _ => return None,
        };
        let items: Vec<_> = self
            .members()
            .into_iter()
            .filter(|n| n.kind() == Kind::Tab && n.list() == node.list())
            .collect();
        let at = items.iter().position(|n| n.id() == node.id())?;
        let index = match key {
            NamedKey::Home => 0,
            NamedKey::End => items.len() - 1,
            _ => {
                let next = at as isize + step;
                if !list.loop_focus.get_val() && (next < 0 || next >= items.len() as isize) {
                    return None;
                }
                next.rem_euclid(items.len() as isize) as usize
            }
        };
        Some(items[index].id())
    }
}
