//! Retained Item identity and the shared Item -> Root proposal boundary.
mod parts;
use super::{AccordionChangeEvent, AccordionChangeReason, AccordionContext};
use crate::bindings::Bindings;
use gfx_ui::{build::BuildContext, ids::ElementId, layout::LayoutTreeScope, var::StateCell};
pub(super) use parts::ItemReading;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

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
    config: RefCell<Config>,
    bindings: Bindings,
    changed: StateCell<u64>,
    parts: Cell<[Option<(ElementId, u64)>; 2]>,
    serial: Cell<u64>,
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
            config: RefCell::default(),
            bindings: Bindings::default(),
            changed: StateCell::default(),
            parts: Cell::default(),
            serial: Cell::default(),
        }))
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
        // A callback destructor may inspect or replace this Item; never drop it under a borrow.
        drop(previous);
        if !self.0.alive.get() || self.0.generation.get() != generation {
            return Ok(());
        }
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
        Ok(())
    }
    fn notify(weak: &Weak<Inner>, generation: u64) {
        if let Some(inner) = weak
            .upgrade()
            .filter(|i| i.alive.get() && i.generation.get() == generation)
        {
            inner.changed.set(inner.changed.get_val().wrapping_add(1));
        }
    }
    pub fn retire(&self) {
        self.0.alive.set(false);
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.bindings.clear();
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
