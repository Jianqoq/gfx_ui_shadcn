use super::{
    RadioGroupItemState,
    model::{Flags, Inner as GroupInner, Model},
};
use gfx_ui::{
    build::{BuildContext, InteractionHandle, Widget},
    elements::Rect,
    ids::ElementId,
    layout::StyleExt,
    var::StateCell,
};
use std::{
    any::Any,
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    id: Cell<Option<ElementId>>,
    pub alive: Cell<bool>,
    generation: Cell<u64>,
    value: RefCell<Option<T>>,
    model: RefCell<Option<Weak<GroupInner<T>>>>,
    own: RefCell<RadioGroupItemState>,
    handle: RefCell<Option<InteractionHandle>>,
    hit_handle: RefCell<Option<InteractionHandle>>,
    visible: RefCell<Option<Rc<dyn Fn() -> bool>>>,
    native_button: Cell<bool>,
    pub checked: StateCell<bool>,
    pub flags: StateCell<Flags>,
}
#[derive(Clone)]
pub(super) struct Member<T: Clone + PartialEq + 'static>(pub Rc<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Default for Member<T> {
    fn default() -> Self {
        Self(Rc::new(Inner {
            id: Cell::default(),
            alive: Cell::new(true),
            generation: Cell::default(),
            value: RefCell::default(),
            model: RefCell::default(),
            own: RefCell::default(),
            handle: RefCell::default(),
            hit_handle: RefCell::default(),
            visible: RefCell::default(),
            native_button: Cell::default(),
            checked: StateCell::default(),
            flags: StateCell::default(),
        }))
    }
}
impl<T: Clone + PartialEq + 'static> Member<T> {
    pub fn mount(&self, id: ElementId, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.id.set(Some(id));
        let member = self.clone();
        ctx.on_unmount(id, move |_| {
            member.retire();
            Ok(())
        })?;
        Ok(())
    }
    pub fn id(&self) -> ElementId {
        self.0.id.get().expect("mounted radio item")
    }
    pub fn generation(&self) -> u64 {
        self.0.generation.get()
    }
    pub fn value(&self) -> Option<T> {
        self.0.value.borrow().clone()
    }
    pub fn matches(&self, value: Option<&T>) -> bool {
        self.0.value.borrow().as_ref() == value
    }
    pub fn model(&self) -> Option<Model<T>> {
        self.0
            .model
            .borrow()
            .as_ref()
            .and_then(Weak::upgrade)
            .map(Model)
    }
    pub fn belongs_to(&self, model: &Model<T>) -> bool {
        self.0.alive.get()
            && self
                .0
                .model
                .borrow()
                .as_ref()
                .is_some_and(|m| Weak::ptr_eq(m, &Rc::downgrade(&model.0)))
    }
    pub fn visible(&self) -> bool {
        self.0.visible.borrow().as_ref().is_some_and(|f| f())
    }
    pub fn flags(&self) -> Flags {
        let own = self.0.own.borrow();
        if let Some(model) = self.model() {
            let mut flags = model.flags(&own);
            flags.disabled |= !model.0.alive.get();
            flags
        } else {
            Flags {
                disabled: own.disabled.get_val(),
                read_only: own.read_only.get_val(),
                required: own.required.get_val(),
                invalid: own.invalid.get_val(),
            }
        }
    }
    pub fn configure(
        &self,
        model: Option<Model<T>>,
        value: T,
        state: &RadioGroupItemState,
        native_button: bool,
        root: &Rect,
        hit: &Rect,
    ) {
        if let Some(old) = self.model() {
            old.unregister(self)
        }
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        *self.0.model.borrow_mut() = model.as_ref().map(|m| Rc::downgrade(&m.0));
        *self.0.value.borrow_mut() = Some(value);
        *self.0.own.borrow_mut() = state.clone();
        *self.0.handle.borrow_mut() = Some(root.interaction_handle());
        *self.0.hit_handle.borrow_mut() = Some(hit.interaction_handle());
        self.0.native_button.set(native_button);
        let visible = root.get_visible();
        *self.0.visible.borrow_mut() = Some(Rc::new(move || visible.is_visible()));
        if let Some(model) = model {
            model.register(self)
        } else {
            self.refresh()
        }
    }
    pub fn refresh(&self) {
        if !self.0.alive.get() {
            return;
        }
        if let Some(model) = self.model() {
            model.refresh()
        } else {
            // Base Radio's standalone fallback is checked only for a string-valued empty string.
            let value = self.0.value.borrow();
            let checked = value.as_ref().is_some_and(|v| {
                let v = v as &dyn Any;
                v.downcast_ref::<String>().is_some_and(String::is_empty)
                    || v.downcast_ref::<&'static str>()
                        .is_some_and(|s| s.is_empty())
            });
            drop(value);
            self.publish(checked, true);
        }
    }
    pub fn publish(&self, checked: bool, tab_stop: bool) {
        let flags = self.flags();
        self.0.flags.set_if_changed(flags);
        self.0.checked.set_if_changed(checked);
        if let Some(handle) = self.0.handle.borrow().as_ref() {
            handle.set_enabled(!(self.0.native_button.get() && flags.disabled));
            handle.set_tab_stop(tab_stop);
        }
        if let Some(handle) = self.0.hit_handle.borrow().as_ref() {
            handle.set_enabled(!(self.0.native_button.get() && flags.disabled));
        }
    }
    fn retire(&self) {
        if self.0.alive.replace(false) {
            self.0
                .generation
                .set(self.0.generation.get().wrapping_add(1));
            if let Some(model) = self.model() {
                model.unregister(self)
            }
            if let Some(handle) = self.0.handle.borrow().as_ref() {
                handle.set_tab_stop(false)
            }
        }
    }
}
