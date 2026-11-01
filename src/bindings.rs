use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    var::{Dependency, Derived, DerivedCell, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Own computations with the node, including when application code retains the widget after removal.
#[derive(Clone, Default)]
pub(crate) struct Bindings(Rc<RefCell<Vec<Retire>>>);
type Retire = Box<dyn FnOnce()>;
struct OwnerLease(Bindings);
impl Drop for OwnerLease {
    fn drop(&mut self) {
        self.0.clear();
    }
}
impl Bindings {
    pub fn attach(&self, ctx: &mut BuildContext, id: ElementId) -> gfx_ui::errors::Result<()> {
        // Node removal invokes the callback; whole-context teardown only drops it. Owning
        // cleanup in the lease covers both paths even when the widget is retained elsewhere.
        let lease = OwnerLease(self.clone());
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(())
    }
    pub fn on_retire(&self, retire: impl FnOnce() + 'static) {
        self.0.borrow_mut().push(Box::new(retire));
    }
    pub fn clear(&self) {
        let retired = std::mem::take(&mut *self.0.borrow_mut());
        for cancel in retired {
            cancel();
        }
    }
    pub fn cell<T: Copy + PartialEq + 'static>(
        &self,
        inputs: impl IntoIterator<Item = Dependency>,
        compute: impl Fn() -> T + 'static,
    ) -> DerivedCell<T> {
        let value = DerivedCell::computed_eq(inputs, compute);
        let owner = value.clone();
        self.0
            .borrow_mut()
            .push(Box::new(move || owner.clear_bindings()));
        value
    }
    pub fn value<T: PartialEq + 'static>(
        &self,
        inputs: impl IntoIterator<Item = Dependency>,
        compute: impl Fn() -> T + 'static,
    ) -> Derived<T> {
        let value = Derived::computed_eq(inputs, compute);
        let owner = value.clone();
        self.0
            .borrow_mut()
            .push(Box::new(move || owner.clear_bindings()));
        value
    }
    pub fn watch<T: Copy + 'static>(&self, source: &StateCell<T>, apply: impl Fn(T) + 'static) {
        // Own cancellation before the eager delivery: that callback may clear/rebind this
        // scope. Registering afterward resurrected an observer from the retired source.
        let apply = Rc::new(apply);
        let notify = apply.clone();
        // Source delivery copies callbacks before invocation. Unsubscribing alone cannot cancel
        // a callback already copied by that publication; a replacement must still win.
        let active = Rc::new(Cell::new(true));
        let live = active.clone();
        let watch = source.watch(move |value| {
            if active.get() {
                notify(value);
            }
        });
        self.on_retire(move || {
            live.set(false);
            drop(watch)
        });
        apply(source.get_val());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};
    use std::cell::Cell;
    #[test]
    fn a_callback_copied_before_replacement_cannot_publish_from_the_retired_source() {
        let old = StateCell::new(0);
        let current = StateCell::new(42);
        let scope = Bindings::default();
        let value = Rc::new(Cell::new(-1));
        let owner = scope.clone();
        let next = current.clone();
        let output = value.clone();
        let _first = old.watch(move |v| {
            if v == 1 {
                owner.clear();
                let output = output.clone();
                owner.watch(&next, move |v| output.set(v));
            }
        });
        let output = value.clone();
        scope.watch(&old, move |v| output.set(v));
        assert_eq!(value.get(), 0);
        old.set(1);
        assert_eq!(
            value.get(),
            42,
            "a copied callback outlived its owned binding"
        );
        current.set(50);
        assert_eq!(value.get(), 50);
        scope.clear();
        current.set(60);
        assert_eq!(value.get(), 50);
    }
    #[test]
    fn initial_watch_delivery_cannot_register_an_old_observer_after_scope_replacement() {
        let old = StateCell::new(0);
        let replacement = StateCell::new(42);
        let output = Rc::new(Cell::new(-1));
        let scope = Bindings::default();
        let owner = scope.clone();
        let new = replacement.clone();
        let out = output.clone();
        scope.watch(&old, move |value| {
            out.set(value);
            if value == 0 {
                owner.clear();
                let out = out.clone();
                owner.watch(&new, move |v| out.set(v));
            }
        });
        assert_eq!(output.get(), 42);
        old.set(7);
        assert_eq!(
            output.get(),
            42,
            "initial delivery retired the old subscription before it could be registered"
        );
        replacement.set(43);
        assert_eq!(output.get(), 43);
    }

    #[test]
    fn native_node_removal_cleans_once_and_supports_reentrant_retirement() {
        with_build_context(|ctx| {
            let mut owner = Rect::build(ctx).unwrap();
            let scope = Bindings::default();
            scope.attach(ctx, owner.id()).unwrap();
            let count = Rc::new(Cell::new(0));
            let calls = count.clone();
            let reentrant = scope.clone();
            scope.on_retire(move || {
                reentrant.clear();
                calls.set(calls.get() + 1);
            });
            owner.drop_events(ctx).unwrap();
            assert_eq!(
                count.get(),
                0,
                "input rebinding must preserve the owner cleanup lease"
            );
            ctx.remove(owner.id()).unwrap();
            assert_eq!(count.get(), 1);
            scope.clear();
            assert_eq!(count.get(), 1);
        });
    }

    #[test]
    fn retained_binding_scopes_retire_when_the_native_window_context_closes() {
        let retained = Rc::new(RefCell::new(None));
        let output = retained.clone();
        let released = Rc::new(Cell::new(false));
        let flag = released.clone();
        with_build_context(|ctx| {
            let owner = Rect::build(ctx).unwrap();
            let scope = Bindings::default();
            scope.attach(ctx, owner.id()).unwrap();
            scope.on_retire(move || flag.set(true));
            *output.borrow_mut() = Some(scope);
        });
        assert!(
            released.get(),
            "retained bindings kept application resources after the native context closed"
        );
        retained.borrow().as_ref().unwrap().clear();
        assert!(released.get());
    }
}
