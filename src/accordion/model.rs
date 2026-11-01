//! One window-owned selection source, with weak contexts and reentrant proposal protection.
use super::{
    AccordionChangeEvent, AccordionChangeReason, AccordionEvents, AccordionState, state::next_value,
};
use crate::bindings::Bindings;
use gfx_ui::{build::BuildContext, layout::LayoutTreeScope, var::StateCell};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Default)]
struct Config {
    state: AccordionState,
    events: AccordionEvents,
}
struct Inner {
    alive: Cell<bool>,
    generation: Cell<u64>,
    scope: LayoutTreeScope,
    config: RefCell<Config>,
    bindings: Bindings,
    changed: StateCell<u64>,
    indices: super::index::Indices,
}
#[derive(Clone)]
pub(super) struct Model(Rc<Inner>);
/// A stable, weak reference to this root's current configuration.
#[derive(Clone)]
pub struct AccordionContext(Weak<Inner>);
impl Model {
    pub fn new(ctx: &BuildContext) -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            generation: Cell::new(0),
            scope: ctx.tree.scope().clone(),
            config: RefCell::default(),
            bindings: Bindings::default(),
            changed: StateCell::default(),
            indices: super::index::Indices::default(),
        }))
    }
    pub fn context(&self) -> AccordionContext {
        AccordionContext(Rc::downgrade(&self.0))
    }
    pub fn configure(&self, state: &AccordionState, events: AccordionEvents) {
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        let generation = self.0.generation.get();
        self.0.bindings.clear();
        let retired = self.0.config.replace(Config {
            state: state.clone(),
            events,
        });
        // Retain old callback resources until the new sources and all Item flags are coherent.
        // Their destructors may inspect or replace the context; release them after publication,
        // outside every model borrow, so no half-old snapshot or resurrected watcher is exposed.
        if !self.0.alive.get() || self.0.generation.get() != generation {
            return;
        }
        let weak = Rc::downgrade(&self.0);
        let watch = state.value.watch(move || Self::notify(&weak, generation));
        self.0.bindings.on_retire(move || drop(watch));
        for source in [
            &state.disabled,
            &state.multiple,
            &state.keep_mounted,
            &state.hidden_until_found,
        ] {
            let weak = Rc::downgrade(&self.0);
            let watch = source.watch(move |_| Self::notify(&weak, generation));
            self.0.bindings.on_retire(move || drop(watch));
        }
        let weak = Rc::downgrade(&self.0);
        let watch = state
            .orientation
            .watch(move |_| Self::notify(&weak, generation));
        self.0.bindings.on_retire(move || drop(watch));
        Self::notify(&Rc::downgrade(&self.0), generation);
        drop(retired);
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
        // An Item removed before its first prepare still has index -1. Retirement must notify
        // every subscriber directly, rather than relying on a changed index to clear its flags.
        self.0.changed.set(self.0.changed.get_val().wrapping_add(1));
        self.0.indices.retire();
        // Actual unmount retires application callbacks and source ownership even when a host
        // retains the widget/controller. This fixes lifetime ownership, not just notifications.
        self.0.config.replace(Config::default());
    }
    fn request(
        &self,
        value: &str,
        open: bool,
        details: &mut AccordionChangeEvent,
    ) -> anyhow::Result<bool> {
        self.request_with(value, open, details, |_| Ok(()), || true)
    }
    fn request_with(
        &self,
        value: &str,
        open: bool,
        details: &mut AccordionChangeEvent,
        before_root: impl FnOnce(&mut AccordionChangeEvent) -> anyhow::Result<()>,
        item_is_current: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        let generation = self.0.generation.get();
        let (state, handler) = {
            let config = self.0.config.borrow();
            (config.state.clone(), config.events.on_value_change.clone())
        };
        if !self.0.alive.get()
            || (details.reason == AccordionChangeReason::TriggerPress && state.disabled.get_val())
        {
            return Ok(false);
        }
        let revision = state.value.revision();
        let next = next_value(
            &state.value.get_ref(),
            state.multiple.get_val(),
            value,
            open,
        );
        let current = |details: &AccordionChangeEvent| {
            !details.is_canceled()
                && self.0.alive.get()
                && self.0.generation.get() == generation
                && item_is_current()
                && (details.reason != AccordionChangeReason::TriggerPress
                    || !state.disabled.get_val())
        };
        // Item and Root share one proposal boundary. Capture the value revision before either
        // callback so an explicit Item publication cannot be overwritten by the Root commit.
        before_root(details)?;
        if !current(details) {
            return Ok(false);
        }
        if let Some(handler) = handler {
            handler(&next, details)?;
        }
        if !current(details) {
            return Ok(false);
        }
        // An explicit same-value publication or round trip by application code still wins.
        if !state.controlled && state.value.revision() == revision {
            state.value.set(next);
        }
        Ok(true)
    }
}
impl AccordionContext {
    pub(super) fn same_instance(&self, other: &Self) -> bool {
        Weak::ptr_eq(&self.0, &other.0)
    }
    pub(super) fn register_index(
        &self,
        id: gfx_ui::ids::ElementId,
        index: &StateCell<isize>,
        scope: &Bindings,
    ) -> anyhow::Result<()> {
        self.model()?.0.indices.register(id, index, scope);
        Ok(())
    }
    pub(super) fn refresh_indices(
        &self,
        ctx: &BuildContext,
        anchor: gfx_ui::ids::ElementId,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.model()?.0.indices.refresh(ctx.tree, anchor)
    }
    fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|i| i.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Accordion context has retired"))
    }
    pub fn state(&self) -> anyhow::Result<AccordionState> {
        Ok(self.model()?.0.config.borrow().state.clone())
    }
    /// An application request uses the source's `none` reason, independently of input disability.
    pub fn request_open(&self, value: &str, open: bool) -> anyhow::Result<bool> {
        self.model()?.request(
            value,
            open,
            &mut AccordionChangeEvent::new(AccordionChangeReason::None, None, None),
        )
    }
    pub(super) fn changes(&self) -> anyhow::Result<StateCell<u64>> {
        Ok(self.model()?.0.changed.clone())
    }
    pub(super) fn request_item(
        &self,
        value: &str,
        open: bool,
        details: &mut AccordionChangeEvent,
        before_root: impl FnOnce(&mut AccordionChangeEvent) -> anyhow::Result<()>,
        item_is_current: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        self.model()?
            .request_with(value, open, details, before_root, item_is_current)
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.model()?.0.scope == ctx.tree.scope().clone(),
            "Accordion context belongs to another window"
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replaced_callback_resources_can_read_the_new_context_while_dropping() {
        struct ReadOnDrop(AccordionContext, Rc<Cell<bool>>);
        impl Drop for ReadOnDrop {
            fn drop(&mut self) {
                let state = self.0.state().unwrap();
                assert_eq!(&*state.value.get_ref(), &["replacement"]);
                self.1.set(true);
            }
        }
        gfx_ui::testing::with_build_context(|ctx| {
            let model = Model::new(ctx);
            let read = Rc::new(Cell::new(false));
            let guard = ReadOnDrop(model.context(), read.clone());
            model.configure(
                &AccordionState::default(),
                AccordionEvents::new(move |_, _| {
                    let _guard = &guard;
                    Ok(())
                }),
            );
            model.configure(
                &AccordionState::new(vec!["replacement".into()]),
                AccordionEvents::default(),
            );
            assert!(read.get());
        });
    }
    #[test]
    fn retirement_releases_application_callbacks_even_when_the_widget_model_is_retained() {
        struct Released(Rc<Cell<bool>>);
        impl Drop for Released {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }
        gfx_ui::testing::with_build_context(|ctx| {
            let model = Model::new(ctx);
            let released = Rc::new(Cell::new(false));
            let guard = Released(released.clone());
            model.configure(
                &AccordionState::default(),
                AccordionEvents::new(move |_, _| {
                    let _guard = &guard;
                    Ok(())
                }),
            );
            model.retire();
            assert!(
                released.get(),
                "retired root retained application callback resources"
            );
        });
    }
    #[test]
    fn disability_blocks_trigger_input_but_not_explicit_application_requests() {
        gfx_ui::testing::with_build_context(|ctx| {
            let model = Model::new(ctx);
            let state = AccordionState::default();
            state.disabled.set(true);
            model.configure(&state, AccordionEvents::default());
            let mut event =
                AccordionChangeEvent::new(AccordionChangeReason::TriggerPress, None, None);
            assert!(!model.request("blocked", true, &mut event).unwrap());
            assert!(state.value.get_ref().is_empty());
            model.context().request_open("application", true).unwrap();
            assert_eq!(&*state.value.get_ref(), &["application"]);
        });
    }
    #[test]
    fn a_copied_old_source_observer_cannot_publish_after_reconfiguration() {
        gfx_ui::testing::with_build_context(|ctx| {
            let model = Model::new(ctx);
            let a = AccordionState::default();
            let b = AccordionState::default();
            let owner = model.clone();
            let replacement = b.clone();
            let _first = a
                .value
                .watch(move || owner.configure(&replacement, AccordionEvents::default()));
            model.configure(&a, AccordionEvents::default());
            let count = Rc::new(Cell::new(0));
            let output = count.clone();
            let _observe = model.0.changed.watch(move |_| output.set(output.get() + 1));
            a.value.set(vec!["old".into()]);
            assert_eq!(
                count.get(),
                1,
                "a retired source notified the new configuration"
            );
            b.value.set(vec!["new".into()]);
            assert_eq!(count.get(), 2);
        });
    }
    #[test]
    fn retired_and_cross_window_contexts_are_rejected() {
        gfx_ui::testing::with_build_context(|ctx| {
            let model = Model::new(ctx);
            let context = model.context();
            context.validate(ctx).unwrap();
            gfx_ui::testing::with_build_context(|other| assert!(context.validate(other).is_err()));
            model.retire();
            assert!(context.request_open("a", true).is_err());
        });
    }
    #[test]
    fn reentrant_configuration_replacement_rejects_an_older_proposal() {
        gfx_ui::testing::with_build_context(|ctx| {
            let model = Model::new(ctx);
            let a = AccordionState::default();
            let b = AccordionState::default();
            let replacement = b.clone();
            let owner = model.clone();
            model.configure(
                &a,
                AccordionEvents::new(move |_, _| {
                    owner.configure(&replacement, AccordionEvents::default());
                    Ok(())
                }),
            );
            assert!(!model.context().request_open("old", true).unwrap());
            assert!(a.value.get_ref().is_empty());
            assert!(b.value.get_ref().is_empty());
            model.context().request_open("current", true).unwrap();
            assert_eq!(&*b.value.get_ref(), &["current"]);
        });
    }
}
