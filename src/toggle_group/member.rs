use super::{Orientation, ToggleGroupProps, model::Model};
use crate::{
    bindings::Bindings,
    layout_direction::LayoutDirection,
    toggle::{Toggle, ToggleSize, ToggleState, ToggleVariant},
    toolbar_navigation::Item as ToolbarItem,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildId,
    ids::ElementId,
    input::{ElementState, Key},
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
    pub orientation: Orientation,
    pub first: bool,
    pub last: bool,
}
impl Default for MemberConfig {
    fn default() -> Self {
        let p = ToggleGroupProps::default();
        Self {
            variant: p.variant,
            size: p.size,
            spacing: p.spacing,
            orientation: Orientation::Horizontal,
            first: false,
            last: false,
        }
    }
}
impl MemberConfig {
    pub(crate) fn borders(self, base: f32) -> gfx_ui::props::BorderWidths {
        let mut widths = gfx_ui::props::BorderWidths::all(base);
        if self.spacing == 0.0 && !self.first {
            match self.orientation {
                Orientation::Horizontal => widths.left = 0.0,
                Orientation::Vertical => widths.top = 0.0,
            }
        }
        widths
    }
    pub(crate) fn radius(self, standalone: f32, joined: f32) -> gfx_ui::props::BorderRadius {
        if self.spacing != 0.0 {
            return gfx_ui::props::BorderRadius::all(standalone);
        }
        let mut radius = gfx_ui::props::BorderRadius::all(0.0);
        match self.orientation {
            Orientation::Horizontal => {
                if self.first {
                    radius.top_left = joined;
                    radius.bottom_left = joined;
                }
                if self.last {
                    radius.top_right = joined;
                    radius.bottom_right = joined;
                }
            }
            Orientation::Vertical => {
                if self.first {
                    radius.top_left = joined;
                    radius.top_right = joined;
                }
                if self.last {
                    radius.bottom_left = joined;
                    radius.bottom_right = joined;
                }
            }
        }
        radius
    }
}

struct Inner {
    model: Weak<super::model::Inner>,
    value: String,
    key: Cell<Option<DynChildId>>,
    element: Cell<Option<ElementId>>,
    alive: Cell<bool>,
    pub config: StateCell<MemberConfig>,
    layout_direction: StateCell<LayoutDirection>,
    pressed: StateCell<bool>,
    group_disabled: StateCell<bool>,
    disabled: RefCell<StateCell<bool>>,
    toolbar: RefCell<Option<ToolbarItem>>,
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
            layout_direction: model.layout_direction().clone(),
            pressed: StateCell::default(),
            group_disabled: StateCell::default(),
            disabled: RefCell::default(),
            toolbar: RefCell::default(),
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
                .toolbar
                .borrow()
                .as_ref()
                .is_some_and(ToolbarItem::is_visible)
    }
    pub(crate) fn config(&self) -> StateCell<MemberConfig> {
        self.0.config.clone()
    }
    pub(crate) fn layout_direction(&self) -> StateCell<LayoutDirection> {
        self.0.layout_direction.clone()
    }
    pub(super) fn set_tab_stop(&self, tab_stop: bool) {
        if let Some(toolbar) = self.0.toolbar.borrow().as_ref() {
            toolbar.set_local_tab_stop(tab_stop);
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
            self.set_tab_stop(false);
        }
    }
    pub(crate) fn bind(
        &self,
        scope: &Bindings,
        toggle: &mut Toggle,
        ctx: &mut BuildContext,
        state: &ToggleState,
    ) -> gfx_ui::errors::Result<ToggleState> {
        if self.0.element.replace(Some(toggle.id())).is_none() {
            // The candidate joins the committed order after it is configured. Seed its
            // own recipe and model inputs before creating the paint transition targets.
            self.with_model(|model| model.initialize_member(self));
        }
        *self.0.disabled.borrow_mut() = state.disabled.clone();
        let previous = self.0.toolbar.borrow().clone();
        let toolbar = if let Some(previous) = previous {
            previous
        } else {
            let toolbar = ToolbarItem::new(ctx, toggle.root.as_ref())?;
            self.0.toolbar.replace(Some(toolbar.clone()));
            toolbar
        };
        toolbar.install_focus(ctx, toggle.root.as_mut());
        let own = state.disabled.clone();
        let group = self.0.group_disabled.clone();
        let inherited = toolbar.disabled();
        let disabled = scope.cell(
            [own.dependency(), group.dependency(), inherited.dependency()],
            move || own.get_val() || group.get_val() || inherited.get_val(),
        );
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
        toggle.root.on_keyboard_input(ctx, move |e, modifiers| {
            if toolbar.has_toolbar() {
                if let Some(target) = toolbar.target(e, modifiers) {
                    e.request_focus(target);
                }
                return Ok(());
            }
            if e.event.state == ElementState::Pressed
                && modifiers.is_empty()
                && let Key::Named(key) = e.event.logical_key
                && let Some(target) = item
                    .0
                    .model
                    .upgrade()
                    .and_then(|model| Model(model).target(key))
            {
                e.request_focus(target);
            }
            Ok(())
        });
        self.with_model(|model| model.refresh());
        Ok(effective)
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

#[cfg(test)]
mod geometry_tests {
    use super::*;
    #[test]
    fn official_joined_edges_and_corners_follow_axis_and_committed_first_last_members() {
        for end_radius in [10.0, 8.0] {
            for (orientation, first, last, corners, borders) in [
                (
                    Orientation::Horizontal,
                    true,
                    false,
                    [end_radius, 0.0, 0.0, end_radius],
                    [1.0, 1.0, 1.0, 1.0],
                ),
                (
                    Orientation::Horizontal,
                    false,
                    false,
                    [0.0; 4],
                    [0.0, 1.0, 1.0, 1.0],
                ),
                (
                    Orientation::Horizontal,
                    false,
                    true,
                    [0.0, end_radius, end_radius, 0.0],
                    [0.0, 1.0, 1.0, 1.0],
                ),
                (
                    Orientation::Vertical,
                    true,
                    false,
                    [end_radius, end_radius, 0.0, 0.0],
                    [1.0, 1.0, 1.0, 1.0],
                ),
                (
                    Orientation::Vertical,
                    false,
                    true,
                    [0.0, 0.0, end_radius, end_radius],
                    [1.0, 0.0, 1.0, 1.0],
                ),
                (Orientation::Vertical, true, true, [end_radius; 4], [1.0; 4]),
            ] {
                let c = MemberConfig {
                    spacing: 0.0,
                    orientation,
                    first,
                    last,
                    ..Default::default()
                };
                let r = c.radius(6.0, end_radius);
                let b = c.borders(1.0);
                assert_eq!(
                    [r.top_left, r.top_right, r.bottom_right, r.bottom_left],
                    corners
                );
                assert_eq!([b.left, b.top, b.right, b.bottom], borders);
                assert_eq!(c.borders(0.0), gfx_ui::props::BorderWidths::all(0.0));
                let separated = MemberConfig { spacing: 2.0, ..c };
                assert_eq!(
                    separated.radius(6.0, end_radius),
                    gfx_ui::props::BorderRadius::all(6.0)
                );
                assert_eq!(
                    separated.borders(1.0),
                    gfx_ui::props::BorderWidths::all(1.0)
                );
            }
        }
    }
}
