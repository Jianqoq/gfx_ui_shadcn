use super::{Orientation, hierarchy::Hierarchy};
use crate::direction::{Direction, DirectionReading, use_direction};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::{ModifiersState, NamedKey},
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum KeyboardGroup {
    List(Orientation),
    Content,
}

impl KeyboardGroup {
    pub fn forward(
        self,
        key: NamedKey,
        modifiers: ModifiersState,
        direction: Direction,
    ) -> Option<bool> {
        if !modifiers.is_empty() {
            return None;
        }
        match key {
            NamedKey::ArrowRight if self != Self::List(Orientation::Vertical) => {
                Some(direction == Direction::Ltr)
            }
            NamedKey::ArrowLeft if self != Self::List(Orientation::Vertical) => {
                Some(direction == Direction::Rtl)
            }
            NamedKey::ArrowDown if self != Self::List(Orientation::Horizontal) => Some(true),
            NamedKey::ArrowUp if self != Self::List(Orientation::Horizontal) => Some(false),
            _ => None,
        }
    }

    // Only the outer List opts out of Base UI's focus loop. A nested List
    // participates in its parent's group, even when the action is a trigger.
    pub fn adjacent(self, index: usize, len: usize, forward: bool) -> Option<usize> {
        if len < 2 || index >= len {
            return None;
        }
        match (forward, index) {
            (true, i) if i == len - 1 => (self == Self::Content).then_some(0),
            (false, 0) => (self == Self::Content).then_some(len - 1),
            (true, i) => Some(i + 1),
            (false, i) => Some(i - 1),
        }
    }
}

pub(super) struct KeyboardScope {
    pub direction: DirectionReading,
    pub is_content: bool,
}

impl KeyboardScope {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        is_content: bool,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let scope = Rc::new(Self {
            direction: use_direction(ctx, owner)?,
            is_content,
        });
        let hierarchy = ctx.window_shared(Hierarchy::default);
        if let Some(hierarchy) = hierarchy.upgrade() {
            hierarchy.register_group(ctx, owner.id(), &scope)?;
        }
        Ok(scope)
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.prepare(ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_content_cycles_and_never_refocuses_a_single_action() {
        let content = KeyboardGroup::Content;
        assert_eq!(content.adjacent(2, 3, true), Some(0));
        assert_eq!(content.adjacent(0, 3, false), Some(2));
        for axis in [Orientation::Horizontal, Orientation::Vertical] {
            let list = KeyboardGroup::List(axis);
            assert_eq!(list.adjacent(2, 3, true), None);
            assert_eq!(list.adjacent(0, 3, false), None);
            assert_eq!(list.adjacent(1, 3, true), Some(2));
            assert_eq!(list.adjacent(1, 3, false), Some(0));
        }
        for forward in [true, false] {
            assert_eq!(content.adjacent(0, 1, forward), None);
            assert_eq!(content.adjacent(0, 0, forward), None);
        }
    }

    #[test]
    fn composite_arrows_follow_their_own_axis_and_leave_shortcuts_alone() {
        let horizontal = KeyboardGroup::List(Orientation::Horizontal);
        let vertical = KeyboardGroup::List(Orientation::Vertical);
        let content = KeyboardGroup::Content;
        let plain = ModifiersState::empty();
        let right = NamedKey::ArrowRight;
        let up = NamedKey::ArrowUp;
        assert_eq!(horizontal.forward(up, plain, Direction::Ltr), None);
        assert_eq!(vertical.forward(right, plain, Direction::Ltr), None);
        assert_eq!(content.forward(right, plain, Direction::Rtl), Some(false));
        assert_eq!(content.forward(up, plain, Direction::Ltr), Some(false));
        for modifier in [
            ModifiersState::SHIFT,
            ModifiersState::CONTROL,
            ModifiersState::ALT,
            ModifiersState::SUPER,
        ] {
            assert_eq!(horizontal.forward(right, modifier, Direction::Ltr), None);
            assert_eq!(vertical.forward(up, modifier, Direction::Ltr), None);
            assert_eq!(content.forward(right, modifier, Direction::Ltr), None);
        }
    }
}
