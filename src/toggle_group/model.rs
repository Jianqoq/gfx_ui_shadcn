use super::{
    ToggleGroupEvents, ToggleGroupProps, ToggleGroupState,
    member::{Member, MemberConfig},
};
use crate::{
    checkable::ChangeDecision,
    layout_direction::LayoutDirection,
    toggle::{ToggleEvents, ToggleState},
};
use gfx_ui::{
    elements::DynChildId,
    ids::ElementId,
    input::NamedKey,
    interaction::component_event::Activated,
    scene::event_ctx::EventCtx,
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

#[derive(Clone)]
pub(super) struct Model(pub(super) Rc<Inner>);
pub(super) struct Inner {
    alive: Cell<bool>,
    generation: Cell<u64>,
    state: RefCell<ToggleGroupState>,
    events: RefCell<ToggleGroupEvents>,
    config: Cell<MemberConfig>,
    order: RefCell<Vec<DynChildId>>,
    items: RefCell<HashMap<DynChildId, Member>>,
    tab_owner: Cell<Option<DynChildId>>,
    foreground: StateCell<Option<DynChildId>>,
    layout_direction: StateCell<LayoutDirection>,
}
impl Default for Model {
    fn default() -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            generation: Cell::new(0),
            state: RefCell::default(),
            events: RefCell::default(),
            config: Cell::default(),
            order: RefCell::default(),
            items: RefCell::default(),
            tab_owner: Cell::default(),
            foreground: StateCell::default(),
            layout_direction: StateCell::default(),
        }))
    }
}
impl Model {
    pub(super) fn configure(
        &self,
        state: &ToggleGroupState,
        props: ToggleGroupProps<'_>,
        events: ToggleGroupEvents,
    ) {
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        *self.0.state.borrow_mut() = state.clone();
        *self.0.events.borrow_mut() = events;
        self.0.config.set(MemberConfig {
            variant: props.variant,
            size: props.size,
            spacing: props.spacing,
            ..MemberConfig::default()
        });
    }
    pub(super) fn foreground(&self) -> &StateCell<Option<DynChildId>> {
        &self.0.foreground
    }
    pub(super) fn layout_direction(&self) -> &StateCell<LayoutDirection> {
        &self.0.layout_direction
    }
    pub(super) fn reserve(&self, id: DynChildId, item: Member) {
        self.0.items.borrow_mut().insert(id, item);
    }
    pub(super) fn reject(&self, id: DynChildId) {
        let item = self.0.items.borrow_mut().remove(&id);
        if let Some(i) = item {
            i.retire()
        }
    }
    pub(super) fn order(&self) -> Vec<DynChildId> {
        self.0.order.borrow().clone()
    }
    pub(super) fn commit(&self, ids: &[DynChildId]) {
        if !self.0.alive.get() {
            return;
        }
        let old = self.0.order.replace(ids.to_vec());
        for id in old.into_iter().filter(|id| !ids.contains(id)) {
            self.reject(id)
        }
        self.refresh();
    }
    fn items(&self) -> Vec<(DynChildId, Member)> {
        let order = self.0.order.borrow();
        let items = self.0.items.borrow();
        order
            .iter()
            .filter_map(|id| items.get(id).cloned().map(|i| (*id, i)))
            .collect()
    }
    pub(super) fn refresh(&self) {
        if !self.0.alive.get() {
            return;
        }
        let state = self.0.state.borrow().clone();
        let values = state.value.get_ref().clone();
        let items = self.items();
        let owner = self
            .0
            .tab_owner
            .get()
            .filter(|key| {
                items
                    .iter()
                    .any(|(id, m)| id == key && m.available() && !state.disabled.get_val())
            })
            .or_else(|| {
                items
                    .iter()
                    .find(|(_, m)| m.available() && !state.disabled.get_val())
                    .map(|(id, _)| *id)
            });
        self.0.tab_owner.set(owner);
        let mut config = self.0.config.get();
        config.orientation = state.orientation.get_val();
        let count = items.len();
        let foreground = self.0.foreground.get_val();
        if !items
            .iter()
            .any(|(id, m)| Some(*id) == foreground && m.available() && !state.disabled.get_val())
        {
            self.0.foreground.set_if_changed(None)
        }
        batch(|| {
            for (index, (id, item)) in items.into_iter().enumerate() {
                item.publish(
                    MemberConfig {
                        first: index == 0,
                        last: index + 1 == count,
                        ..config
                    },
                    values.iter().any(|v| v == item.value()),
                    state.disabled.get_val(),
                    owner == Some(id),
                );
            }
        });
    }
    pub(super) fn focus(&self, id: DynChildId, focused: bool) {
        if focused && self.0.alive.get() && self.0.order.borrow().contains(&id) {
            self.0.tab_owner.set(Some(id));
            // Focus is presentation/navigation state: it does not recompute selection, joined
            // geometry or layout. These direct handles cannot invoke model observers.
            {
                let order = self.0.order.borrow();
                let items = self.0.items.borrow();
                for key in order.iter() {
                    if let Some(item) = items.get(key) {
                        item.set_tab_stop(*key == id)
                    }
                }
            }
            self.0.foreground.set_if_changed(Some(id));
        } else if self.0.foreground.get_val() == Some(id) {
            self.0.foreground.set_if_changed(None)
        }
    }
    pub(super) fn target(&self, from: DynChildId, key: NamedKey) -> Option<ElementId> {
        let state = self.0.state.borrow().clone();
        if state.disabled.get_val() {
            return None;
        }
        // The pinned shadcn wrapper forwards data-orientation but omits the primitive's
        // orientation prop. Its visually vertical groups therefore retain horizontal keys.
        // This matches the installed reference; do not infer keyboard behavior from CSS.
        let step = match key {
            NamedKey::Home | NamedKey::End => None,
            NamedKey::ArrowLeft => Some(if state.right_to_left() { 1 } else { -1 }),
            NamedKey::ArrowRight => Some(if state.right_to_left() { -1 } else { 1 }),
            _ => return None,
        };
        let items = self
            .items()
            .into_iter()
            .filter(|(_, i)| i.available())
            .collect::<Vec<_>>();
        if items.is_empty() {
            return None;
        }
        let index = match step {
            None if key == NamedKey::End => items.len() - 1,
            None => 0,
            Some(step) => {
                let at = items.iter().position(|(id, _)| *id == from)? as isize;
                let next = at + step;
                if state.loop_focus.get_val() {
                    next.rem_euclid(items.len() as isize) as usize
                } else {
                    next.clamp(0, items.len() as isize - 1) as usize
                }
            }
        };
        items[index].1.element()
    }
    pub(super) fn request(
        &self,
        item: &Member,
        state: &ToggleState,
        owner: impl Fn() -> bool,
        events: &ToggleEvents,
        e: &mut EventCtx<Activated>,
    ) -> anyhow::Result<bool> {
        self.propose(item, state, owner, |change| match change {
            Proposed::Item(next) => match &events.on_pressed_change {
                Some(callback) => callback(next, e),
                None => Ok(ChangeDecision::Accept),
            },
            Proposed::Group(proposal) => {
                let callback = self.0.events.borrow().on_value_change.clone();
                match callback {
                    Some(callback) => callback(proposal, e),
                    None => Ok(ChangeDecision::Accept),
                }
            }
        })
    }
    fn propose(
        &self,
        item: &Member,
        state: &ToggleState,
        owner: impl Fn() -> bool,
        mut accept: impl FnMut(Proposed<'_>) -> anyhow::Result<ChangeDecision>,
    ) -> anyhow::Result<bool> {
        let current = self.0.state.borrow().clone();
        let generation = self.0.generation.get();
        let valid = || {
            owner()
                && self.0.alive.get()
                && generation == self.0.generation.get()
                && item.live()
                && item
                    .key()
                    .is_some_and(|id| self.0.order.borrow().contains(&id))
        };
        // Availability gates the initial native click. Accepted callbacks may disable
        // Root or Item synchronously without canceling the already-dispatched proposal.
        if !valid() || current.disabled.get_val() || state.disabled.get_val() {
            return Ok(false);
        }
        let next = !item.pressed();
        let revision = current.value.revision();
        let value = item.value();
        let proposal = selection(
            &current.value.get_ref(),
            value,
            next,
            current.multiple.get_val(),
        );
        if accept(Proposed::Item(next))? != ChangeDecision::Accept || !valid() {
            return Ok(false);
        }
        if accept(Proposed::Group(&proposal))? != ChangeDecision::Accept || !valid() {
            return Ok(false);
        }
        // Explicit controlled publications made by either callback own the result.
        if current.value.revision() == revision {
            current.value.set_if_changed(proposal)
        }
        Ok(true)
    }
    pub(super) fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.order.borrow_mut().clear();
        let items = std::mem::take(&mut *self.0.items.borrow_mut());
        for item in items.into_values() {
            item.retire()
        }
        self.0.foreground.set_if_changed(None);
        // Unmount ends model ownership even if application code retains the group.
        // Replace outside a RefMut so dropping user captures cannot reenter a held borrow.
        self.0.events.replace(ToggleGroupEvents::default());
        self.0.state.replace(ToggleGroupState::default());
    }
}
enum Proposed<'a> {
    Item(bool),
    Group(&'a [String]),
}
fn selection(current: &[String], value: &str, pressed: bool, multiple: bool) -> Vec<String> {
    if !multiple {
        return if pressed {
            vec![value.to_owned()]
        } else {
            vec![]
        };
    }
    let mut next = current.to_vec();
    if pressed {
        next.push(value.to_owned())
    } else if let Some(i) = next.iter().position(|v| v == value) {
        next.remove(i);
    }
    next
}
#[cfg(test)]
mod tests;
