use super::{ToggleGroupProps, model::Model};
use crate::{
    bindings::Bindings,
    toggle::{Toggle, ToggleSize, ToggleState, ToggleVariant},
};
use gfx_ui::{
    build::{BuildContext, InteractionHandle, Widget},
    elements::DynChildId,
    ids::ElementId,
    input::{ElementState, Key},
    layout::StyleExt,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MemberConfig {
    pub variant: Option<ToggleVariant>,
    pub size: Option<ToggleSize>,
    pub spacing: f32,
}
impl Default for MemberConfig {
    fn default() -> Self {
        let p = ToggleGroupProps::default();
        Self {
            variant: p.variant,
            size: p.size,
            spacing: p.spacing,
        }
    }
}
struct Inner {
    model: Weak<super::model::Inner>,
    value: String,
    key: Cell<Option<DynChildId>>,
    element: Cell<Option<ElementId>>,
    alive: Cell<bool>,
    pub config: StateCell<MemberConfig>,
    pressed: StateCell<bool>,
    group_disabled: StateCell<bool>,
    disabled: RefCell<StateCell<bool>>,
    handle: RefCell<Option<InteractionHandle>>,
    visible: RefCell<Option<Rc<dyn Fn() -> bool>>>,
}
#[derive(Clone)]
pub(crate) struct Member(Rc<Inner>);
impl Member {
    fn with_model(&self, apply: impl FnOnce(Model)) {
        if let Some(model) = self.0.model.upgrade() {
            apply(Model(model))
        }
    }

    pub(super) fn new(model: &Model, value: String) -> Self {
        Self(Rc::new(Inner {
            model: Rc::downgrade(&model.0),
            value,
            key: Cell::default(),
            element: Cell::default(),
            alive: Cell::new(true),
            config: StateCell::default(),
            pressed: StateCell::default(),
            group_disabled: StateCell::default(),
            disabled: RefCell::default(),
            handle: RefCell::default(),
            visible: RefCell::default(),
        }))
    }
    pub(super) fn key(&self) -> Option<DynChildId> {
        self.0.key.get()
    }
    pub(super) fn set_key(&self, id: DynChildId) {
        self.0.key.set(Some(id))
    }
    pub(super) fn value(&self) -> &str {
        &self.0.value
    }
    pub(super) fn pressed(&self) -> bool {
        self.0.pressed.get_val()
    }
    pub(super) fn element(&self) -> Option<ElementId> {
        self.0.element.get()
    }
    pub(super) fn live(&self) -> bool {
        self.0.alive.get()
    }
    pub(super) fn available(&self) -> bool {
        self.live()
            && !self.0.disabled.borrow().get_val()
            && self
                .0
                .visible
                .borrow()
                .as_ref()
                .is_some_and(|visible| visible())
    }
    pub(crate) fn config(&self) -> StateCell<MemberConfig> {
        self.0.config.clone()
    }
    pub(super) fn set_tab_stop(&self, tab_stop: bool) {
        if let Some(handle) = self.0.handle.borrow().as_ref() {
            handle.set_tab_stop(tab_stop)
        }
    }
    pub(super) fn publish(
        &self,
        config: MemberConfig,
        pressed: bool,
        disabled: bool,
        tab_stop: bool,
    ) {
        self.0.config.set_if_changed(config);
        self.0.pressed.set_if_changed(pressed);
        self.0.group_disabled.set_if_changed(disabled);
        self.set_tab_stop(tab_stop);
    }
    pub(super) fn retire(&self) {
        if self.0.alive.replace(false) {
            if let Some(key) = self.key() {
                self.with_model(|model| model.focus(key, false))
            };
            if let Some(handle) = self.0.handle.borrow().as_ref() {
                handle.set_tab_stop(false)
            }
        }
    }
    pub(crate) fn bind(
        &self,
        scope: &Bindings,
        toggle: &mut Toggle,
        ctx: &mut BuildContext,
        state: &ToggleState,
    ) -> ToggleState {
        self.0.element.set(Some(toggle.id()));
        *self.0.disabled.borrow_mut() = state.disabled.clone();
        *self.0.handle.borrow_mut() = Some(toggle.root.interaction_handle());
        *self.0.visible.borrow_mut() = Some({
            let visible = toggle.root.get_visible();
            Rc::new(move || visible.is_visible())
        });
        let own = state.disabled.clone();
        let group = self.0.group_disabled.clone();
        let disabled = scope.cell([own.dependency(), group.dependency()], move || {
            own.get_val() || group.get_val()
        });
        let effective = ToggleState {
            pressed: self.0.pressed.clone(),
            disabled: disabled.as_state().clone(),
            invalid: state.invalid.clone(),
        };
        let item = self.clone();
        scope.watch(&state.disabled, move |_| {
            item.with_model(|model| model.refresh())
        });
        let item = self.clone();
        toggle.root.on_focused(ctx, move |_| {
            if let Some(id) = item.key() {
                item.with_model(|model| model.focus(id, true))
            };
            Ok(())
        });
        let item = self.clone();
        toggle.root.on_blurred(ctx, move |_| {
            if let Some(id) = item.key() {
                item.with_model(|model| model.focus(id, false))
            };
            Ok(())
        });
        let item = self.clone();
        toggle.root.on_visible(ctx, move |_| {
            item.with_model(|model| model.refresh());
            Ok(())
        });
        let item = self.clone();
        toggle.root.on_keyboard_input(ctx, move |e, _| {
            if e.event.state == ElementState::Pressed
                && let Key::Named(key) = e.event.logical_key
                && let Some(from) = item.key()
                && let Some(target) = item
                    .0
                    .model
                    .upgrade()
                    .and_then(|model| Model(model).target(from, key))
            {
                e.request_focus(target);
            }
            Ok(())
        });
        self.with_model(|model| model.refresh());
        effective
    }
    pub(super) fn attach(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let item = self.clone();
        ctx.on_unmount(id, move |_| {
            item.retire();
            Ok(())
        })?;
        Ok(())
    }
    pub(crate) fn request(
        &self,
        state: &ToggleState,
        owner: impl Fn() -> bool,
        events: &crate::toggle::ToggleEvents,
        e: &mut gfx_ui::scene::event_ctx::EventCtx<gfx_ui::interaction::component_event::Activated>,
    ) -> anyhow::Result<bool> {
        match self.0.model.upgrade() {
            Some(model) => Model(model).request(self, state, owner, events, e),
            None => Ok(false),
        }
    }
}
