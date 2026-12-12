//! Position and typeahead navigation shared by all popup menu families.
use super::*;
use gfx_ui::{
    input::{ElementState, Key, KeyInput, ModifiersState, NamedKey},
    layout::{LayoutNode, LayoutTree},
    scene::event_ctx::EventCtx,
};
use std::time::{Duration, Instant};

// Base UI's MenuRoot overrides Floating UI's 750 ms default.
const MENU_RESET: Duration = Duration::from_millis(500);

impl Row {
    fn visible(&self, tree: &LayoutTree) -> bool {
        tree.node(self.id)
            .is_ok_and(|node| node.ancestors().all(LayoutNode::is_visible))
    }
}

impl Model {
    pub fn focus_edge(
        &self,
        ctx: &BuildContext,
        edge: EntryFocus,
    ) -> anyhow::Result<Option<ElementId>> {
        if edge == EntryFocus::Popup {
            return Ok(self.popup.get());
        }
        self.refresh(ctx)?;
        let rows = self.rows.borrow();
        Ok(visible_step(
            rows.order.len(),
            None,
            edge == EntryFocus::First,
            false,
            |i| rows.order[i].visible(ctx.tree),
        )
        .map(|i| rows.order[i].id))
    }

    pub fn keyboard(
        &self,
        e: &mut EventCtx<KeyInput>,
        modifiers: ModifiersState,
        active: Option<ElementId>,
    ) -> anyhow::Result<()> {
        if e.event.state != ElementState::Pressed
            || !self.dialog.is_open()
            || self.disabled.get_val()
        {
            return Ok(());
        }
        let key = e.event.logical_key.clone();
        let (enter, leave) = match self.direction.get_val() {
            Direction::Ltr => (NamedKey::ArrowRight, NamedKey::ArrowLeft),
            Direction::Rtl => (NamedKey::ArrowLeft, NamedKey::ArrowRight),
        };
        if key == Key::Named(leave) && self.parent.borrow().is_some() {
            self.dialog.request_change(
                false,
                DialogChangeReason::ListNavigation,
                None,
                Some(ActivationSource::Keyboard),
            )?;
            return Ok(());
        }
        let now = Instant::now();
        let typing = self.typeahead.borrow().active_at(now);
        let character = crate::typeahead::character(&key, modifiers, typing);
        // The renderer arms a Space press for activation on release. Stop it on
        // keydown, even if the prefix still points at the very same checkbox.
        if character == Some(' ') || (typing && key == Key::Named(NamedKey::Space)) {
            e.prevent_keyboard_activation();
        }
        let ctx = e.build_context()?;
        self.refresh(&ctx)?;
        let rows = self.rows.borrow();
        let index = active.and_then(|id| rows.order.iter().position(|row| row.id == id));
        if key == Key::Named(enter) {
            let child = index.and_then(|i| {
                let row = &rows.order[i];
                if row.disabled.get_val() {
                    return None;
                }
                Some((row.id, row.child.as_ref()?.clone()))
            });
            drop(rows);
            if let Some((id, child)) = child
                && let Some(child) = child.model()
            {
                child.open_at(id, EntryFocus::First)?;
                return Ok(());
            }
            return self.relay_bar_key(e, &key);
        }
        let visible = |i: usize| rows.order[i].visible(ctx.tree);
        let target = match key {
            Key::Named(edge @ (NamedKey::Home | NamedKey::End)) => visible_step(
                rows.order.len(),
                None,
                edge == NamedKey::Home,
                false,
                visible,
            ),
            Key::Named(arrow @ (NamedKey::ArrowUp | NamedKey::ArrowDown)) => visible_step(
                rows.order.len(),
                index,
                arrow == NamedKey::ArrowDown,
                self.behavior.get().loop_focus,
                visible,
            ),
            _ => character.and_then(|c| {
                // Menu keeps disabled rows in navigation and prefix search. A row
                // hidden by itself or an ancestor has no keyboard destination.
                self.typeahead
                    .borrow_mut()
                    .find_in(&rows.order, c, index, now, MENU_RESET, |row| {
                        row.visible(ctx.tree).then_some(row.label.as_str())
                    })
            }),
        }
        .map(|index| rows.order[index].id);
        drop(rows);
        if let Some(id) = target {
            e.request_focus(id);
        } else if key == Key::Named(leave) {
            self.relay_bar_key(e, &key)?;
        }
        Ok(())
    }

    fn relay_bar_key(&self, event: &mut EventCtx<KeyInput>, key: &Key) -> anyhow::Result<()> {
        // A submenu's trigger is a row inside its parent. Forward navigation from a
        // leaf moves relative to the owning bar trigger, at any depth.
        if let Some(owner) = self.bar.borrow().as_ref()
            && let Some(bar) = owner.model()
            && let Some(trigger) = owner.active_trigger()
            && let Some(next) = bar.keyboard_target(&event.build_context()?, trigger, key, true)?
        {
            event.request_focus(next);
        }
        Ok(())
    }
}

fn visible_step(
    len: usize,
    mut from: Option<usize>,
    forward: bool,
    wrap: bool,
    visible: impl Fn(usize) -> bool,
) -> Option<usize> {
    for _ in 0..len {
        let next = step(len, from, forward, wrap)?;
        if visible(next) {
            return Some(next);
        }
        from = Some(next);
    }
    None
}

pub(in crate::dropdown_menu) fn step(
    len: usize,
    from: Option<usize>,
    forward: bool,
    wrap: bool,
) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match (from, forward) {
        (None, true) => Some(0),
        (None, false) => Some(last),
        (Some(i), true) if i < last => Some(i + 1),
        (Some(i), false) if i > 0 => Some(i - 1),
        (Some(_), true) if wrap => Some(0),
        (Some(_), false) if wrap => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_typeahead_restarts_after_500_ms_and_extends_on_each_key() {
        let start = Instant::now();
        let labels = ["Show grid", "Show labels", "Logs"];
        let mut session = Typeahead::default();
        let mut press = |key, current, ms| {
            session.find_in(
                &labels,
                key,
                current,
                start + Duration::from_millis(ms),
                MENU_RESET,
                |s| Some(*s),
            )
        };
        assert_eq!(press('s', None, 0), Some(0));
        assert_eq!(press('h', Some(0), 499), Some(0));
        assert_eq!(press('o', Some(0), 600), Some(0));
        assert_eq!(press('w', Some(0), 700), Some(0));
        assert_eq!(press(' ', Some(0), 800), Some(0));
        assert_eq!(press('l', Some(0), 1299), Some(1));
        assert_eq!(press('l', Some(1), 1799), Some(2));
    }

    #[test]
    fn hidden_slots_never_trap_focus_or_loop_forever() {
        let visible = |n| n == 1 || n == 3;
        assert_eq!(visible_step(5, None, true, false, visible), Some(1));
        assert_eq!(visible_step(5, None, false, false, visible), Some(3));
        assert_eq!(visible_step(5, Some(1), true, false, visible), Some(3));
        assert_eq!(visible_step(5, Some(3), true, false, visible), None);
        assert_eq!(visible_step(5, Some(3), true, true, visible), Some(1));
        assert_eq!(visible_step(5, Some(1), false, true, visible), Some(3));
        assert_eq!(visible_step(5, Some(1), true, true, |_| false), None);
        assert_eq!(visible_step(0, None, true, true, |_| true), None);
    }

    #[test]
    fn navigation_has_explicit_empty_single_and_non_looping_edges() {
        assert_eq!(step(0, None, true, true), None);
        assert_eq!(step(3, None, true, false), Some(0));
        assert_eq!(step(3, None, false, false), Some(2));
        assert_eq!(step(3, Some(0), false, true), Some(2));
        assert_eq!(step(3, Some(0), false, false), None);
        assert_eq!(step(3, Some(2), true, true), Some(0));
        assert_eq!(step(3, Some(2), true, false), None);
        assert_eq!(step(1, Some(0), true, true), Some(0));
    }
}
