//! Read-only edge and visibility subscriptions tied to the native consumer lifetime.
use super::{
    MessageScrollerProvider,
    geometry::{Scrollable, Visibility},
};
use crate::bindings::Bindings;
use gfx_ui::{build::BuildContext, errors::Result, ids::ElementId};
use std::{cell::Cell, rc::Rc};

#[must_use = "store the subscription for as long as the consumer needs updates"]
pub struct MessageScrollerSubscription(Bindings);

impl Drop for MessageScrollerSubscription {
    fn drop(&mut self) {
        self.0.clear();
    }
}

impl MessageScrollerSubscription {
    fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        provider: &MessageScrollerProvider,
    ) -> Result<Self> {
        provider.validate(ctx)?;
        ctx.validate_owner(owner)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, owner)?;
        Ok(Self(bindings))
    }
}

impl MessageScrollerProvider {
    /// Deliver the current edge state and subsequent changes until the consumer or lease retires.
    pub fn watch_scrollable(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        apply: impl Fn(Scrollable) + 'static,
    ) -> Result<MessageScrollerSubscription> {
        let lease = MessageScrollerSubscription::new(ctx, owner, self)?;
        let provider = self.downgrade();
        lease.0.watch(&self.0.edges, move |edges| {
            if provider.upgrade().is_some_and(|inner| inner.alive.get()) {
                apply(edges);
            }
        });
        Ok(lease)
    }

    /// Observe visible message IDs lazily. Removing the last consumer stops visibility scans.
    pub fn watch_visibility(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        apply: impl Fn(Visibility) + 'static,
    ) -> Result<MessageScrollerSubscription> {
        let lease = MessageScrollerSubscription::new(ctx, owner, self)?;
        let reading = self.visibility()?;
        let snapshot = reading.snapshot()?;
        let provider = self.downgrade();
        let live = Rc::new(Cell::new(true));
        let active = live.clone();
        let apply = Rc::new(apply);
        let notify = apply.clone();
        let watch = self.0.visibility.watch(move || {
            if active.get()
                && let Some(inner) = provider.upgrade().filter(|inner| inner.alive.get())
            {
                let value = inner.visibility.get().borrow().clone();
                notify(value);
            }
        });
        lease.0.on_retire(move || {
            live.set(false);
            drop(watch);
            drop(reading);
        });
        apply(snapshot);
        Ok(lease)
    }
}
