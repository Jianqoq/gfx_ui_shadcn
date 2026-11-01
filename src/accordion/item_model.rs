//! Retained Item identity and the shared Item -> Root proposal boundary.
use super::{AccordionChangeEvent, AccordionChangeReason, AccordionContext};
use gfx_ui::{build::BuildContext, ids::ElementId, layout::LayoutTreeScope, var::StateCell};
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
        let previous = self.0.config.replace(Config {
            root: Some(root.clone()),
            value: value.unwrap_or(&self.0.fallback).to_owned(),
            disabled: disabled.cloned().unwrap_or_default(),
            events,
        });
        // A callback destructor may inspect or replace this Item; never drop it under a borrow.
        drop(previous);
        Ok(())
    }
    pub fn retire(&self) {
        self.0.alive.set(false);
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.config.replace(Config::default());
    }
    fn request(&self, open: bool, details: &mut AccordionChangeEvent) -> anyhow::Result<bool> {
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
mod tests {
    use super::*;
    use crate::accordion::{Accordion, AccordionEvents, AccordionState};
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

    #[test]
    fn callback_retirement_rejects_an_old_item_transaction() {
        with_build_context(|ctx| {
            let mut root = Accordion::build(ctx).unwrap();
            let state = AccordionState::default();
            let calls = Rc::new(Cell::new(0));
            let count = calls.clone();
            root.configure(
                ctx,
                &state,
                AccordionEvents::new(move |_, _| {
                    count.set(count.get() + 1);
                    Ok(())
                }),
            )
            .unwrap();
            let node = Rect::build(ctx).unwrap();
            let model = ItemModel::new(ctx, node.id());
            let owner = model.clone();
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("retired"),
                    None,
                    AccordionItemEvents::new(move |_, _| {
                        owner.retire();
                        Ok(())
                    }),
                )
                .unwrap();
            assert!(!model.context().request_open(true).unwrap());
            assert!(model.context().value().is_err());
            assert_eq!(calls.get(), 0);
            assert!(state.value.get_ref().is_empty());
        });
    }

    #[test]
    fn root_replacement_inside_the_item_callback_retires_the_old_root_proposal() {
        with_build_context(|ctx| {
            let root = super::super::model::Model::new(ctx);
            let first = AccordionState::default();
            let replacement = AccordionState::default();
            let next = replacement.clone();
            let calls = Rc::new(Cell::new(0));
            let count = calls.clone();
            root.configure(
                &first,
                AccordionEvents::new(move |_, _| {
                    count.set(count.get() + 1);
                    Ok(())
                }),
            );
            let node = Rect::build(ctx).unwrap();
            let model = ItemModel::new(ctx, node.id());
            let owner = root.clone();
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("a"),
                    None,
                    AccordionItemEvents::new(move |_, _| {
                        owner.configure(&next, AccordionEvents::default());
                        Ok(())
                    }),
                )
                .unwrap();
            assert!(!model.context().request_open(true).unwrap());
            assert_eq!(
                calls.get(),
                0,
                "the old Root callback ran after configuration replacement"
            );
            assert!(first.value.get_ref().is_empty());
            assert!(replacement.value.get_ref().is_empty());
        });
    }

    #[test]
    fn disabled_input_is_blocked_before_callbacks_and_rechecked_after_item_and_root_callbacks() {
        with_build_context(|ctx| {
            let mut root = Accordion::build(ctx).unwrap();
            let state = AccordionState::default();
            root.configure(ctx, &state, AccordionEvents::default())
                .unwrap();
            let node = Rect::build(ctx).unwrap();
            let model = ItemModel::new(ctx, node.id());
            let disabled = StateCell::new(true);
            let calls = Rc::new(Cell::new(0));
            let count = calls.clone();
            let own = disabled.clone();
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("a"),
                    Some(&disabled),
                    AccordionItemEvents::new(move |_, _| {
                        count.set(count.get() + 1);
                        own.set(true);
                        Ok(())
                    }),
                )
                .unwrap();
            let input =
                || AccordionChangeEvent::new(AccordionChangeReason::TriggerPress, None, None);
            assert!(!model.request(true, &mut input()).unwrap());
            assert_eq!(calls.get(), 0);
            disabled.set(false);
            assert!(!model.request(true, &mut input()).unwrap());
            assert_eq!(calls.get(), 1);
            assert!(state.value.get_ref().is_empty());
            disabled.set(false);
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("a"),
                    Some(&disabled),
                    AccordionItemEvents::default(),
                )
                .unwrap();
            let root_disabled = state.disabled.clone();
            root.configure(
                ctx,
                &state,
                AccordionEvents::new(move |_, _| {
                    root_disabled.set(true);
                    Ok(())
                }),
            )
            .unwrap();
            assert!(!model.request(true, &mut input()).unwrap());
            assert!(state.value.get_ref().is_empty());
            assert!(model.context().request_open(true).unwrap());
            assert_eq!(&*state.value.get_ref(), &["a"]);
        });
    }

    #[test]
    fn item_contexts_validate_window_and_do_not_keep_retired_owners_alive() {
        struct Released(Rc<Cell<bool>>);
        impl Drop for Released {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }
        with_build_context(|ctx| {
            let mut root = Accordion::build(ctx).unwrap();
            root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
                .unwrap();
            let node = Rect::build(ctx).unwrap();
            let model = ItemModel::new(ctx, node.id());
            let released = Rc::new(Cell::new(false));
            let guard = Released(released.clone());
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("a"),
                    None,
                    AccordionItemEvents::new(move |_, _| {
                        let _guard = &guard;
                        Ok(())
                    }),
                )
                .unwrap();
            let context = model.context();
            with_build_context(|other| {
                assert!(context.validate(other).is_err());
                assert!(
                    model
                        .configure(
                            other,
                            &root.context(),
                            Some("invalid"),
                            None,
                            AccordionItemEvents::default()
                        )
                        .is_err()
                );
            });
            assert_eq!(context.value().unwrap(), "a");
            model.retire();
            assert!(released.get(), "retirement retained application callbacks");
            assert!(context.request_open(true).is_err());
            assert!(context.is_disabled().is_err());
        });
    }

    #[test]
    fn replacing_an_item_callback_drops_it_outside_borrows_and_preserves_new_configuration() {
        struct ReadOnDrop(AccordionItemContext, Rc<Cell<bool>>);
        impl Drop for ReadOnDrop {
            fn drop(&mut self) {
                assert_eq!(self.0.value().unwrap(), "replacement");
                self.1.set(true);
            }
        }
        with_build_context(|ctx| {
            let mut root = Accordion::build(ctx).unwrap();
            root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
                .unwrap();
            let node = Rect::build(ctx).unwrap();
            let model = ItemModel::new(ctx, node.id());
            let read = Rc::new(Cell::new(false));
            let guard = ReadOnDrop(model.context(), read.clone());
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("old"),
                    None,
                    AccordionItemEvents::new(move |_, _| {
                        let _guard = &guard;
                        Ok(())
                    }),
                )
                .unwrap();
            model
                .configure(
                    ctx,
                    &root.context(),
                    Some("replacement"),
                    None,
                    AccordionItemEvents::default(),
                )
                .unwrap();
            assert!(read.get());
        });
    }
}
