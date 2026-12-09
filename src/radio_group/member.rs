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
    cell::{Cell, OnceCell, RefCell},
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
    fieldset: OnceCell<crate::fieldset::Reading>,
    default_input_checked: OnceCell<bool>,
    pub checked: StateCell<bool>,
    pub flags: StateCell<Flags>,
}
/// The rendered Base state and physical native input availability are different properties.
#[derive(Clone, Debug, PartialEq)]
pub struct RadioGroupItemSnapshot<T> {
    pub value: T,
    pub checked: bool,
    pub disabled: bool,
    pub input_disabled: bool,
    pub native_disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub invalid: bool,
}
#[derive(Clone)]
pub struct RadioGroupItemContext<T: Clone + PartialEq + 'static = String>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> RadioGroupItemContext<T> {
    pub fn snapshot(&self) -> anyhow::Result<RadioGroupItemSnapshot<T>> {
        let member = self
            .0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Member)
            .ok_or_else(|| anyhow::anyhow!("Radio item has retired"))?;
        let value = member
            .value()
            .ok_or_else(|| anyhow::anyhow!("Radio item is not configured"))?;
        let checked = if let Some(model) = member.model() {
            anyhow::ensure!(model.0.alive.get(), "RadioGroup has retired");
            model.state().value.get_ref().as_ref() == Some(&value)
        } else {
            member.0.checked.get_val()
        };
        let flags = member.flags();
        Ok(RadioGroupItemSnapshot {
            value,
            checked,
            disabled: flags.disabled,
            input_disabled: flags.input_disabled,
            native_disabled: member.0.native_button.get() && flags.input_disabled,
            read_only: flags.read_only,
            required: flags.required,
            invalid: flags.invalid,
        })
    }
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
            fieldset: OnceCell::new(),
            default_input_checked: OnceCell::new(),
            checked: StateCell::default(),
            flags: StateCell::default(),
        }))
    }
}
impl<T: Clone + PartialEq + 'static> Member<T> {
    pub fn mount(&self, root: &impl Widget, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = root.id();
        self.0.id.set(Some(id));
        assert!(
            self.0
                .fieldset
                .set(crate::fieldset::Reading::new(ctx, root)?)
                .is_ok(),
            "radio mounted once"
        );
        let member = self.clone();
        ctx.on_unmount(id, move |_| {
            member.retire();
            Ok(())
        })?;
        Ok(())
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "Radio item has retired");
        self.0
            .fieldset
            .get()
            .expect("mounted radio")
            .validate(ctx)?;
        ctx.validate_owner(self.id())?;
        Ok(())
    }
    pub fn context(&self) -> RadioGroupItemContext<T> {
        RadioGroupItemContext(Rc::downgrade(&self.0))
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
    pub fn remember_default_input(&self, checked: bool) {
        self.0.default_input_checked.get_or_init(|| checked);
    }
    pub fn default_input_checked(&self) -> bool {
        self.0.default_input_checked.get().copied().unwrap_or(false)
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
        let mut flags = if let Some(model) = self.model() {
            let mut flags = model.flags(&own);
            flags.disabled |= !model.0.alive.get();
            flags
        } else {
            Flags {
                disabled: own.disabled.get_val(),
                input_disabled: false,
                read_only: own.read_only.get_val(),
                required: own.required.get_val(),
                invalid: own.invalid.get_val(),
            }
        };
        // The hidden input is a sibling of this root. Its native FieldSet ancestry is per
        // item; the nonnative span keeps only Base/application-authored disabled state.
        flags.input_disabled =
            flags.disabled || self.0.fieldset.get().is_some_and(|s| s.is_disabled());
        flags
    }
    pub fn disabled_for_activation(&self) -> bool {
        let flags = self.flags();
        flags.disabled || (self.0.native_button.get() && flags.input_disabled)
    }
    pub fn publish_disabled(
        &self,
        bindings: &crate::bindings::Bindings,
        disabled: &StateCell<bool>,
    ) {
        self.0
            .fieldset
            .get()
            .expect("mounted radio")
            .publish_disabled(bindings, disabled);
    }
    pub fn inherited_disabled(&self) -> StateCell<bool> {
        self.0.fieldset.get().expect("mounted radio").source()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.fieldset.get().expect("mounted radio").prepare(ctx)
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
            handle.set_enabled(!(self.0.native_button.get() && flags.input_disabled));
            handle.set_tab_stop(tab_stop);
        }
        if let Some(handle) = self.0.hit_handle.borrow().as_ref() {
            handle.set_enabled(!(self.0.native_button.get() && flags.input_disabled));
        }
    }
    pub fn retire(&self) {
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
            self.0.model.take();
            // Replace releases the RefCell borrow before application-owned values are dropped.
            self.0.value.replace(None);
            self.0.own.replace(RadioGroupItemState::default());
            self.0.visible.take();
            self.0.handle.take();
            self.0.hit_handle.take();
        }
    }
}
