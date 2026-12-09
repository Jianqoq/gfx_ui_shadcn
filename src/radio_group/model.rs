//! Window-scoped, weak item membership and topology-cached native composite ordering.
use super::member::{Inner as ItemInner, Member};
use super::{
    RadioGroupEvents, RadioGroupItemState, RadioGroupProps, RadioGroupState, RadioGroupSubmission,
    state,
};
use gfx_ui::{
    build::BuildContext, ids::ElementId, input::NamedKey, interaction::component_event::Activated,
    layout::LayoutTreeScope, scene::event_ctx::EventCtx, var::batch,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Flags {
    pub disabled: bool,
    pub input_disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub invalid: bool,
}
struct Config<T: Clone + PartialEq + 'static> {
    state: RadioGroupState<T>,
    events: RadioGroupEvents<T>,
    name: Option<String>,
    form: Option<String>,
}
impl<T: Clone + PartialEq + 'static> Default for Config<T> {
    fn default() -> Self {
        Self {
            state: RadioGroupState::default(),
            events: RadioGroupEvents::default(),
            name: None,
            form: None,
        }
    }
}
#[derive(Clone, Copy)]
struct InputReset {
    value_revision: u64,
    checked: Option<ElementId>,
}

pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    pub alive: Cell<bool>,
    pub generation: Cell<u64>,
    owner: Cell<Option<ElementId>>,
    scope: RefCell<Option<LayoutTreeScope>>,
    config: RefCell<Config<T>>,
    items: RefCell<HashMap<ElementId, Weak<ItemInner<T>>>>,
    order: RefCell<Vec<ElementId>>,
    input_reset: Cell<Option<InputReset>>,
    highlighted: Cell<Option<usize>>,
    touched: Cell<bool>,
    membership: Cell<u64>,
    prepared: Cell<Option<(u64, u64)>>,
    refreshing: Cell<bool>,
    pending: Cell<bool>,
}
#[derive(Clone)]
pub(super) struct Model<T: Clone + PartialEq + 'static>(pub Rc<Inner<T>>);
#[derive(Clone)]
pub struct RadioGroupContext<T: Clone + PartialEq + 'static = String>(pub(super) Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Default for Model<T> {
    fn default() -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            generation: Cell::default(),
            owner: Cell::default(),
            scope: RefCell::default(),
            config: RefCell::default(),
            items: RefCell::default(),
            order: RefCell::default(),
            input_reset: Cell::default(),
            highlighted: Cell::default(),
            touched: Cell::default(),
            membership: Cell::default(),
            prepared: Cell::default(),
            refreshing: Cell::default(),
            pending: Cell::default(),
        }))
    }
}
impl<T: Clone + PartialEq + 'static> RadioGroupContext<T> {
    pub(super) fn model(&self) -> anyhow::Result<Model<T>> {
        let model = self
            .0
            .upgrade()
            .filter(|m| m.alive.get())
            .ok_or_else(|| anyhow::anyhow!("RadioGroup context has retired"))?;
        Ok(Model(model))
    }
    /// Native hosts may submit the typed value without making the widget serialize domain data.
    pub fn submission(&self) -> Option<RadioGroupSubmission<T>> {
        self.model().ok()?.submission()
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn mount(&self, id: ElementId, ctx: &BuildContext) {
        self.0.owner.set(Some(id));
        *self.0.scope.borrow_mut() = Some(ctx.tree.scope().clone());
    }
    pub fn context(&self) -> RadioGroupContext<T> {
        RadioGroupContext(Rc::downgrade(&self.0))
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "RadioGroup context has retired");
        anyhow::ensure!(
            self.0.scope.borrow().as_ref() == Some(ctx.tree.scope()),
            "RadioGroup context belongs to another window"
        );
        Ok(())
    }
    pub fn configure(
        &self,
        state: &RadioGroupState<T>,
        props: RadioGroupProps<'_>,
        events: RadioGroupEvents<T>,
    ) {
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.config.replace(Config {
            state: state.clone(),
            events,
            name: props.name.map(str::to_owned),
            form: props.form.map(str::to_owned),
        });
        self.0.input_reset.set(None);
        self.refresh();
    }
    pub fn state(&self) -> RadioGroupState<T> {
        self.0.config.borrow().state.clone()
    }
    pub fn flags(&self, own: &RadioGroupItemState) -> Flags {
        let c = self.0.config.borrow();
        let s = &c.state;
        Flags {
            disabled: s.disabled.get_val() || own.disabled.get_val(),
            input_disabled: false,
            read_only: s.read_only.get_val() || own.read_only.get_val(),
            required: s.required.get_val() || own.required.get_val(),
            invalid: s.invalid.get_val() || own.invalid.get_val(),
        }
    }
    pub fn register(&self, item: &Member<T>) {
        self.0
            .items
            .borrow_mut()
            .insert(item.id(), Rc::downgrade(&item.0));
        self.changed();
        self.refresh();
    }
    pub fn unregister(&self, item: &Member<T>) {
        let mut items = self.0.items.borrow_mut();
        if items
            .get(&item.id())
            .is_some_and(|m| m.as_ptr() == Rc::as_ptr(&item.0))
        {
            items.remove(&item.id());
            drop(items);
            self.changed();
            self.refresh();
        }
    }
    fn changed(&self) {
        self.0
            .membership
            .set(self.0.membership.get().wrapping_add(1));
    }
    fn members(&self) -> Vec<Member<T>> {
        self.0
            .items
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .map(Member)
            .filter(|m| m.belongs_to(self))
            .collect()
    }
    pub(super) fn ordered(&self) -> Vec<Member<T>> {
        let items = self.0.items.borrow();
        self.0
            .order
            .borrow()
            .iter()
            .filter_map(|id| items.get(id).and_then(Weak::upgrade))
            .map(Member)
            .filter(|m| m.belongs_to(self))
            .collect()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        let version = (ctx.tree.structure_generation(), self.0.membership.get());
        if self.0.prepared.get() == Some(version) {
            return Ok(());
        }
        let mut order = Vec::new();
        let mut stack = vec![self.0.owner.get().expect("mounted radio group")];
        while let Some(id) = stack.pop() {
            let item = self
                .0
                .items
                .borrow()
                .get(&id)
                .and_then(Weak::upgrade)
                .map(Member);
            if item.as_ref().is_some_and(|m| m.belongs_to(self)) {
                order.push(id);
            }
            stack.extend(ctx.tree.children(id)?.into_iter().rev());
        }
        *self.0.order.borrow_mut() = order;
        let items = self.ordered();
        let state = self.state();
        let current = state.value.get_ref();
        for item in &items {
            item.remember_default_input(current.is_some() && item.matches(current.as_ref()));
        }
        if self.0.highlighted.get().is_none() && !items.is_empty() {
            let index = items
                .iter()
                .position(|m| m.matches(current.as_ref()) && current.is_some())
                .or_else(|| items.iter().position(|m| !m.disabled_for_activation()))
                .unwrap_or(0);
            self.0.highlighted.set(Some(index));
        }
        drop(current);
        self.0.prepared.set(Some(version));
        self.refresh();
        Ok(())
    }
    pub fn refresh(&self) {
        if !self.0.alive.get() {
            return;
        }
        self.0.pending.set(true);
        if self.0.refreshing.replace(true) {
            return;
        }
        struct Reset<'a>(&'a Cell<bool>);
        impl Drop for Reset<'_> {
            fn drop(&mut self) {
                self.0.set(false)
            }
        }
        let _reset = Reset(&self.0.refreshing);
        while self.0.pending.replace(false) && self.0.alive.get() {
            let generation = self.0.generation.get();
            let current = self.state().value.get_ref().clone();
            let tab = self
                .0
                .highlighted
                .get()
                .and_then(|index| self.0.order.borrow().get(index).copied());
            let items = self.members();
            batch(|| {
                for item in items {
                    if generation != self.0.generation.get() || !self.0.alive.get() {
                        break;
                    }
                    let checked = current.is_some() && item.matches(current.as_ref());
                    item.publish(checked, tab == Some(item.id()));
                }
            });
        }
    }
    pub fn focus(&self, id: ElementId) {
        let index = self.0.order.borrow().iter().position(|i| *i == id);
        if let Some(index) = index {
            self.0.highlighted.set(Some(index));
            self.refresh();
        }
    }
    pub fn mark_touched(&self) {
        self.0.touched.set(true)
    }
    pub fn select_on_focus(&self, item: &Member<T>) -> bool {
        let f = item.flags();
        !f.disabled && !f.read_only && self.0.touched.replace(false) && !f.input_disabled
    }
    pub fn target(&self, from: ElementId, key: NamedKey) -> Option<ElementId> {
        let s = self.state();
        let step = match key {
            NamedKey::ArrowRight => {
                if s.right_to_left() {
                    -1
                } else {
                    1
                }
            }
            NamedKey::ArrowLeft => {
                if s.right_to_left() {
                    1
                } else {
                    -1
                }
            }
            NamedKey::ArrowDown => 1,
            NamedKey::ArrowUp => -1,
            _ => return None,
        };
        let items = self.ordered();
        let at = items.iter().position(|m| m.id() == from)?;
        for distance in 1..=items.len() {
            let i =
                (at as isize + step * distance as isize).rem_euclid(items.len() as isize) as usize;
            if !items[i].disabled_for_activation() && items[i].visible() {
                return Some(items[i].id());
            }
        }
        None
    }
    pub fn request(
        &self,
        item: &Member<T>,
        item_generation: u64,
        e: &mut EventCtx<Activated>,
    ) -> anyhow::Result<bool> {
        // Availability guards event dispatch. A callback that disables the control is not
        // cancellation in Base UI; only retirement/replacement can invalidate its commit.
        if item.disabled_for_activation() || item.flags().read_only {
            return Ok(false);
        }
        let state = self.state();
        let generation = self.0.generation.get();
        let Some(next) = item.value() else {
            return Ok(false);
        };
        let valid = || {
            self.0.alive.get()
                && self.0.generation.get() == generation
                && item.generation() == item_generation
                && item.belongs_to(self)
                && self.0.order.borrow().contains(&item.id())
        };
        // React's tracker still records the rendered value after HTML reset. An activation can
        // restore the native checkedness even when there is no new rendered value to propose.
        if self.0.input_reset.get().is_some() && valid() && !item.flags().input_disabled {
            self.0.input_reset.set(None);
        }
        let callback = self.0.config.borrow().events.on_value_change.clone();
        state::propose(&state, &next, valid, |next| match callback {
            Some(f) => f(next, e),
            None => Ok(crate::checkable::ChangeDecision::Accept),
        })
    }
    pub fn reset_inputs(&self) {
        // Hidden inputs keep their original default checkedness. A later default-checked
        // input wins in native form order, including a disabled input.
        let checked = self
            .ordered()
            .into_iter()
            .rfind(Member::default_input_checked)
            .map(|item| item.id());
        let value_revision = self.state().value.revision();
        self.0.input_reset.set(Some(InputReset {
            value_revision,
            checked,
        }));
    }
    pub fn checked_input<'a>(
        &self,
        members: &'a [Member<T>],
        state: &RadioGroupState<T>,
    ) -> Option<&'a Member<T>> {
        if let Some(reset) = self.0.input_reset.get()
            && reset.value_revision == state.value.revision()
        {
            return members.iter().find(|item| reset.checked == Some(item.id()));
        }
        let value = state.value.get_ref();
        value
            .as_ref()
            .and_then(|value| members.iter().find(|item| item.matches(Some(value))))
    }
    pub fn submission(&self) -> Option<RadioGroupSubmission<T>> {
        if !self.0.alive.get() {
            return None;
        }
        let c = self.0.config.borrow();
        if c.state.disabled.get_val() {
            return None;
        }
        let name = c.name.clone().filter(|name| !name.is_empty())?;
        let state = c.state.clone();
        let form = c.form.clone();
        drop(c);
        let members = self.ordered();
        let item = self.checked_input(&members, &state)?;
        if item.flags().input_disabled {
            return None;
        }
        Some(RadioGroupSubmission {
            name,
            form,
            value: item.value()?,
        })
    }
    pub fn retire(&self) {
        self.0.alive.set(false);
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.items.borrow_mut().clear();
        self.0.order.borrow_mut().clear();
        // Retained contexts/widgets must not keep callback captures or domain values alive.
        // RefCell::replace releases its borrow before user-owned captured values are dropped.
        self.0.config.replace(Config::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retired_groups_release_domain_values_and_change_callbacks_even_when_context_is_retained() {
        let callback = Rc::new(());
        let callback_weak = Rc::downgrade(&callback);
        let value = Rc::new(());
        let value_weak = Rc::downgrade(&value);
        let model = Model::default();
        let state = RadioGroupState::new(Some(value));
        model.configure(
            &state,
            RadioGroupProps::default(),
            RadioGroupEvents::new(move |_, _| {
                let _ = callback.as_ref();
                Ok(crate::checkable::ChangeDecision::Accept)
            }),
        );
        drop(state);
        let context = model.context();
        assert!(callback_weak.upgrade().is_some());
        assert!(value_weak.upgrade().is_some());
        model.retire();
        assert!(context.model().is_err());
        assert!(context.submission().is_none());
        assert!(callback_weak.upgrade().is_none());
        assert!(value_weak.upgrade().is_none());
    }
}
