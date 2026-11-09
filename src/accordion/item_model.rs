//! Retained Item identity and the shared Item -> Root proposal boundary.
mod parts;
mod view_state;
use super::{AccordionChangeEvent, AccordionChangeReason, AccordionContext};
use crate::bindings::Bindings;
use gfx_ui::{build::BuildContext, ids::ElementId, layout::LayoutTreeScope, var::StateCell};
pub(super) use parts::ItemReading;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
pub use view_state::{AccordionItemSnapshot, AccordionItemState, AccordionTransitionStatus};

pub type AccordionOpenChangeHandler =
    Rc<dyn Fn(bool, &mut AccordionChangeEvent) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct AccordionItemEvents {
    pub on_open_change: Option<AccordionOpenChangeHandler>,
}
impl AccordionItemEvents {
    pub fn new(
        f: impl Fn(bool, &mut AccordionChangeEvent) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_open_change: Some(Rc::new(f)),
        }
    }
}
#[derive(Default)]
struct Config {
    root: Option<AccordionContext>,
    value: String,
    disabled: StateCell<bool>,
    events: AccordionItemEvents,
}
struct Inner {
    alive: Cell<bool>,
    generation: Cell<u64>,
    scope: LayoutTreeScope,
    fallback: String,
    id: ElementId,
    index: StateCell<isize>,
    membership: Bindings,
    registered_root: RefCell<Option<AccordionContext>>,
    config: RefCell<Config>,
    bindings: Bindings,
    changed: StateCell<u64>,
    parts: Cell<[Option<(ElementId, u64)>; 2]>,
    serial: Cell<u64>,
    view: view_state::ViewState,
}
#[derive(Clone)]
pub(super) struct ItemModel(Rc<Inner>);
/// A weak Item handle. Its value and availability follow the current configuration.
#[derive(Clone)]
pub struct AccordionItemContext(Weak<Inner>);
impl ItemModel {
    pub fn new(ctx: &BuildContext, id: ElementId) -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            generation: Cell::default(),
            scope: ctx.tree.scope().clone(),
            // Base generates an ID once per mounted Item, independently of its list index.
            fallback: format!("accordion-item-{id:?}"),
            id,
            index: StateCell::new(-1),
            membership: Bindings::default(),
            registered_root: RefCell::default(),
            config: RefCell::default(),
            bindings: Bindings::default(),
            changed: StateCell::default(),
            parts: Cell::default(),
            serial: Cell::default(),
            view: view_state::ViewState::default(),
        }))
    }
    pub fn refresh_index(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let root = self.0.config.borrow().root.clone();
        if let Some(root) = root {
            root.refresh_indices(ctx, self.0.id)?;
        }
        Ok(())
    }
    pub fn context(&self) -> AccordionItemContext {
        AccordionItemContext(Rc::downgrade(&self.0))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        root: &AccordionContext,
        value: Option<&str>,
        disabled: Option<&StateCell<bool>>,
        events: AccordionItemEvents,
    ) -> anyhow::Result<()> {
        self.context().validate(ctx)?;
        root.validate(ctx)?;
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        let generation = self.0.generation.get();
        self.0.bindings.clear();
        let previous = self.0.config.replace(Config {
            root: Some(root.clone()),
            value: value.unwrap_or(&self.0.fallback).to_owned(),
            disabled: disabled.cloned().unwrap_or_default(),
            events,
        });
        // Keep old resources until the new sources and render flags are coherent. Their
        // destructors may inspect or replace this Item; release them outside every model borrow.
        if !self.0.alive.get() || self.0.generation.get() != generation {
            return Ok(());
        }
        let same_root = self
            .0
            .registered_root
            .borrow()
            .as_ref()
            .is_some_and(|old| old.same_instance(root));
        if !same_root {
            self.0.membership.clear();
            self.0.registered_root.replace(Some(root.clone()));
            root.register_index(self.0.id, &self.0.index, &self.0.membership)?;
        }
        let weak = Rc::downgrade(&self.0);
        self.0
            .bindings
            .watch(&self.0.index, move |_| Self::notify(&weak, generation));
        let root_changes = root.changes()?;
        let disabled = self.0.config.borrow().disabled.clone();
        let weak = Rc::downgrade(&self.0);
        self.0
            .bindings
            .watch(&root_changes, move |_| Self::notify(&weak, generation));
        let weak = Rc::downgrade(&self.0);
        self.0
            .bindings
            .watch(&disabled, move |_| Self::notify(&weak, generation));
        drop(previous);
        Ok(())
    }
    fn notify(weak: &Weak<Inner>, generation: u64) {
        if let Some(inner) = weak
            .upgrade()
            .filter(|i| i.alive.get() && i.generation.get() == generation)
        {
            let model = ItemModel(inner.clone());
            // A retired logical Root is no longer a live render source. Clear retained public
            // flags as well; keeping the previous open/index values outlived their owner.
            if model.update_view().is_err() {
                model.retire_view();
            }
            inner.changed.set(inner.changed.get_val().wrapping_add(1));
        }
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.bindings.clear();
        self.0.membership.clear();
        self.retire_view();
        self.0.registered_root.replace(None);
        self.0.parts.set([None; 2]);
        self.0.config.replace(Config::default());
    }
    fn request(&self, open: bool, details: &mut AccordionChangeEvent) -> anyhow::Result<bool> {
        self.request_guarded(open, details, || true)
    }
    fn request_guarded(
        &self,
        open: bool,
        details: &mut AccordionChangeEvent,
        input_is_current: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        let generation = self.0.generation.get();
        let (root, value, disabled, handler) = {
            let config = self.0.config.borrow();
            (
                config.root.clone().ok_or_else(|| {
                    anyhow::anyhow!("AccordionItem requires its Accordion context")
                })?,
                config.value.clone(),
                config.disabled.clone(),
                config.events.on_open_change.clone(),
            )
        };
        let from_input = details.reason == AccordionChangeReason::TriggerPress;
        let current = || {
            self.0.alive.get()
                && self.0.generation.get() == generation
                && (!from_input || !disabled.get_val())
                && input_is_current()
        };
        if !current() {
            return Ok(false);
        }
        root.request_item(
            &value,
            open,
            details,
            |event| {
                if let Some(handler) = handler {
                    handler(open, event)?;
                }
                Ok(())
            },
            current,
        )
    }
}
impl AccordionItemContext {
    fn model(&self) -> anyhow::Result<ItemModel> {
        self.0
            .upgrade()
            .filter(|i| i.alive.get())
            .map(ItemModel)
            .ok_or_else(|| anyhow::anyhow!("AccordionItem context has retired"))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.model()?.0.scope == ctx.tree.scope().clone(),
            "AccordionItem context belongs to another window"
        );
        Ok(())
    }
    /// Connected composite position; -1 before native preparation or while detached.
    pub fn index(&self) -> anyhow::Result<isize> {
        Ok(self.model()?.0.index.get_val())
    }
    pub fn value(&self) -> anyhow::Result<String> {
        Ok(self.model()?.0.config.borrow().value.clone())
    }
    pub fn is_open(&self) -> anyhow::Result<bool> {
        let (root, value) = {
            let model = self.model()?;
            let config = model.0.config.borrow();
            (
                config.root.clone().ok_or_else(|| {
                    anyhow::anyhow!("AccordionItem requires its Accordion context")
                })?,
                config.value.clone(),
            )
        };
        Ok(root.state()?.value.get_ref().contains(&value))
    }
    pub fn is_disabled(&self) -> anyhow::Result<bool> {
        let (root, disabled) = {
            let model = self.model()?;
            let config = model.0.config.borrow();
            (
                config.root.clone().ok_or_else(|| {
                    anyhow::anyhow!("AccordionItem requires its Accordion context")
                })?,
                config.disabled.get_val(),
            )
        };
        Ok(disabled || root.state()?.disabled.get_val())
    }
    /// Explicit application proposals bypass input disability, as Root value changes do.
    pub fn request_open(&self, open: bool) -> anyhow::Result<bool> {
        self.model()?.request(
            open,
            &mut AccordionChangeEvent::new(AccordionChangeReason::None, None, None),
        )
    }
}

#[cfg(test)]
mod tests;
