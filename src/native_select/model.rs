//! One retained select owns weak window-local option/group registrations and HTML selectedness.
mod availability;
#[cfg(test)]
mod availability_tests;
mod collection;
mod group;
mod navigation;
mod node;
mod notifications;
mod popup;
#[cfg(test)]
mod popup_tests;
mod scrolling;
mod semantics;
#[cfg(test)]
mod tests;
mod transaction;
use super::{
    NativeSelectEvent, NativeSelectEvents, NativeSelectFormSnapshot, NativeSelectState,
    NativeSelectValue, selection::Selection,
};
use crate::{bindings::Bindings, layout_direction::LayoutDirection};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::{State, StateCell},
};
pub(super) use group::Group;
pub(super) use node::Node;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
#[derive(Clone, Default)]
pub(super) struct View {
    pub selection: State<NativeSelectEvent>,
    pub text: State<String>,
    pub measure: State<String>,
    pub popup_measure: State<Option<String>>,
    pub group_measure: State<String>,
    pub grouped_measure: State<String>,
    pub has_groups: StateCell<bool>,
    pub has_grouped: StateCell<bool>,
    pub open: StateCell<bool>,
    pub multiple: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub focused: StateCell<bool>,
    pub direction: StateCell<LayoutDirection>,
}
#[derive(Clone)]
struct Configuration {
    state: NativeSelectState,
    events: NativeSelectEvents,
}
struct Inner {
    alive: Cell<bool>,
    owner: ElementId,
    scope: LayoutTreeScope,
    generation: Cell<u64>,
    epoch: Cell<u64>,
    availability_dirty: Cell<bool>,
    configuration: RefCell<Option<Configuration>>,
    selection: RefCell<Selection<ElementId>>,
    nodes: RefCell<HashMap<ElementId, Weak<node::Entry>>>,
    groups: RefCell<HashMap<ElementId, Weak<group::Entry>>>,
    prepared: Cell<Option<(u64, u64)>>,
    initialized: Cell<bool>,
    published: Cell<u64>,
    view: View,
    fieldset: crate::fieldset::Reading,
    bindings: Bindings,
    redraw: Rc<Cell<bool>>,
    cursor: Cell<Option<ElementId>>,
    anchor: Cell<Option<ElementId>>,
    typing: RefCell<navigation::Typeahead>,
    notification_selection: RefCell<Vec<bool>>,
    popup: popup::Popup,
    scroll: super::scroll::Scroll,
    list_indices: RefCell<HashMap<ElementId, usize>>,
    list_order: RefCell<Vec<ElementId>>,
    logical_order: RefCell<HashMap<Option<ElementId>, Vec<ElementId>>>,
}
#[derive(Clone)]
pub(super) struct Model(Rc<Inner>);
#[derive(Clone)]
pub struct NativeSelectContext(Weak<Inner>);
struct Lease(Model);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl NativeSelectContext {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Native Select has retired"))
    }
    pub fn state(&self) -> anyhow::Result<NativeSelectState> {
        Ok(self.model()?.configuration()?.state)
    }
    pub fn actual_selection(&self) -> anyhow::Result<State<NativeSelectEvent>> {
        Ok(self.model()?.0.view.selection.clone())
    }
    pub fn snapshot(&self) -> anyhow::Result<NativeSelectEvent> {
        Ok(self.model()?.snapshot())
    }
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<NativeSelectFormSnapshot> {
        self.model()?.form_snapshot(name)
    }
    /// Native DOM setter: an unknown value clears selection and does not emit input/change.
    pub fn set_value(&self, value: &str) -> anyhow::Result<()> {
        let model = self.model()?;
        model.edit(|s| s.set_value(value));
        model.reveal_selection();
        Ok(())
    }
    pub fn set_selected_index(&self, index: Option<usize>) -> anyhow::Result<()> {
        let model = self.model()?;
        model.edit(|s| s.set_index(index));
        model.reveal_selection();
        Ok(())
    }
    pub fn reset(&self) -> anyhow::Result<()> {
        self.model()?.edit(Selection::reset);
        Ok(())
    }
    pub fn close(&self) -> anyhow::Result<()> {
        self.model()?.dismiss_popup()
    }
}
impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            owner: root.id(),
            scope: ctx.tree.scope().clone(),
            generation: Cell::new(0),
            epoch: Cell::new(0),
            availability_dirty: Cell::new(true),
            configuration: RefCell::default(),
            selection: RefCell::new(Selection::new(false)),
            nodes: RefCell::default(),
            groups: RefCell::default(),
            prepared: Cell::new(None),
            initialized: Cell::new(false),
            published: Cell::new(0),
            view: View::default(),
            fieldset: crate::fieldset::Reading::new(ctx, root)?,
            bindings: Bindings::default(),
            redraw: root.get_base().get_redraw_signal(),
            cursor: Cell::new(None),
            anchor: Cell::new(None),
            typing: RefCell::default(),
            notification_selection: RefCell::default(),
            popup: popup::Popup::default(),
            scroll: super::scroll::Scroll::default(),
            list_indices: RefCell::default(),
            list_order: RefCell::default(),
            logical_order: RefCell::default(),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn owner(&self) -> ElementId {
        self.0.owner
    }
    pub fn context(&self) -> NativeSelectContext {
        NativeSelectContext(Rc::downgrade(&self.0))
    }
    pub fn view(&self) -> View {
        self.0.view.clone()
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        // Scope is independent of numeric node IDs; reject a foreign window before looking
        // for an owner ID in its unrelated tree, just as other native Owner validations do.
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Native Select belongs to another window"
        );
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Native Select has retired"
        );
        Ok(())
    }
    fn configuration(&self) -> anyhow::Result<Configuration> {
        self.0
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Native Select is not configured"))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &NativeSelectState,
        events: NativeSelectEvents,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.bindings.clear();
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            events,
        }));
        self.0
            .fieldset
            .bind_control_disabled(&self.0.bindings, &state.disabled);
        self.0.published.set(state.value.revision());
        let weak = self.context();
        let value = state.value.clone();
        let watch = value.watch(move || {
            if let Ok(m) = weak.model() {
                m.property_changed();
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        let inherited = self.0.fieldset.source();
        for source in [
            &inherited,
            &state.multiple,
            &state.disabled,
            &state.required,
            &state.invalid,
        ] {
            let weak = self.context();
            self.0.bindings.watch(source, move |_| {
                if let Ok(m) = weak.model() {
                    m.flags_changed();
                }
            });
        }
        if self.0.initialized.get() {
            self.apply_property();
        }
        self.invalidate();
        Ok(())
    }
    /// Native :disabled includes disabled fieldset ancestors, unlike the authored property.
    fn disabled(&self, state: &NativeSelectState) -> bool {
        state.disabled.get_val() || self.0.fieldset.is_disabled()
    }
    fn flags_changed(&self) {
        self.refresh_availability();
        if let Ok(c) = self.configuration() {
            let s = c.state;
            if self.0.selection.borrow().multiple != s.multiple.get_val() {
                self.clear_notification_selection();
            }
            self.0
                .selection
                .borrow_mut()
                .set_multiple(s.multiple.get_val());
            self.0.view.multiple.set_if_changed(s.multiple.get_val());
            self.0.view.disabled.set_if_changed(self.disabled(&s));
            self.0.view.required.set_if_changed(s.required.get_val());
            self.0.view.invalid.set_if_changed(s.invalid.get_val());
            if s.multiple.get_val() {
                self.discard_popup();
            }
            self.invalidate();
            self.publish(false);
        }
    }
    fn property_changed(&self) {
        let Ok(c) = self.configuration() else { return };
        if self.0.published.get() != c.state.value.revision() && self.0.initialized.get() {
            self.apply_property();
        }
    }
    fn apply_property(&self) {
        self.refresh_availability();
        let Ok(c) = self.configuration() else { return };
        let values = c.state.value.get_ref().values().to_vec();
        self.0.selection.borrow_mut().apply_property(&values, false);
        self.0.published.set(c.state.value.revision());
        self.publish(false);
    }
    pub fn invalidate(&self) {
        self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
        self.0.redraw.set(true);
    }
    pub fn snapshot(&self) -> NativeSelectEvent {
        let s = self.0.selection.borrow();
        NativeSelectEvent {
            value: s.value().to_owned(),
            selected_index: s.index(),
            selected_values: s.values(),
        }
    }
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<NativeSelectFormSnapshot> {
        self.refresh_availability();
        let state = self.configuration()?.state;
        let s = self.0.selection.borrow();
        let missing = s.value_missing(state.required.get_val());
        // A disabled ancestor omits successful entries and bars validation, but it must not
        // erase selectedness, the caller's own flag, or the select's valueMissing validity bit.
        let disabled = self.disabled(&state);
        Ok(NativeSelectFormSnapshot {
            entries: s.entries(name, disabled),
            will_validate: !disabled,
            value_missing: missing,
            valid: !missing,
        })
    }
    pub fn edit(&self, change: impl FnOnce(&mut Selection<ElementId>)) {
        self.refresh_availability();
        self.0.initialized.set(true);
        change(&mut self.0.selection.borrow_mut());
        self.publish(true);
    }
    pub fn retire(&self) {
        if self.0.alive.replace(false) {
            self.discard_popup();
            self.0.bindings.clear();
            self.0.configuration.take();
            self.0.nodes.borrow_mut().clear();
            self.0.groups.borrow_mut().clear();
            self.0.list_indices.borrow_mut().clear();
            self.0.list_order.borrow_mut().clear();
            self.0.scroll.retire();
        }
    }
}
