use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    var::{Dependency, Derived, DerivedCell, StateCell},
};
use std::{cell::RefCell, rc::Rc};

/// Own computations with the node, including when application code retains the widget after removal.
#[derive(Clone, Default)]
pub(crate) struct Bindings(Rc<RefCell<Vec<Retire>>>);
type Retire = Box<dyn FnOnce()>;
impl Bindings {
    pub fn attach(&self, ctx: &mut BuildContext, id: ElementId) -> gfx_ui::errors::Result<()> {
        let scope = self.clone();
        ctx.on_unmount(id, move |_| {
            scope.clear();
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
        apply(source.get_val());
        let watch = source.watch(apply);
        self.0.borrow_mut().push(Box::new(move || drop(watch)));
    }
}
