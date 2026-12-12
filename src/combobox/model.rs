//! One native session owns query/selection proposals and virtual list navigation.
mod actions;
pub(super) mod autofill;
mod focus;
mod grid_keyboard;
mod keyboard;
mod node;
mod query;
mod reconcile;
use query::search_text;
#[cfg(test)]
mod tests;
use super::{popup_focus::ComboboxFocusInteraction, state::*};
use crate::{
    bindings::Bindings,
    direction::{DirectionReading, use_direction},
    text_filter::StringFilter,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::{State, StateCell},
};
pub(super) use node::Node;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum PopupExit {
    #[default]
    Automatic,
    Retain,
    Released,
}

#[derive(Clone, Default)]
pub(super) struct View {
    pub open: StateCell<bool>,
    pub exit: StateCell<PopupExit>,
    pub disabled: StateCell<bool>,
    pub retired: StateCell<bool>,
    pub multiple: StateCell<bool>,
    pub grid: StateCell<bool>,
    pub text: State<String>,
    pub has_value: StateCell<bool>,
    pub empty: StateCell<bool>,
}
#[derive(Clone)]
pub(super) struct Configuration<T: Clone + PartialEq + 'static> {
    pub state: ComboboxState<T>,
    pub events: ComboboxEvents<T>,
    pub items: Option<State<Vec<T>>>,
    pub filter: StringFilter,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct FilterInputs {
    generation: u64,
    value: u64,
    query: QueryRevision,
    items: Option<u64>,
    membership: u64,
    topology: u64,
    limit: u64,
    query_changed_after_open: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum QueryRevision {
    Editor(u64),
    Closing(u64),
}
pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    alive: Cell<bool>,
    owner: ElementId,
    scope: LayoutTreeScope,
    generation: Cell<u64>,
    epoch: Cell<u64>,
    command: Cell<u64>,
    configuration: RefCell<Option<Configuration<T>>>,
    nodes: RefCell<HashMap<ElementId, Weak<node::Entry<T>>>>,
    order: RefCell<Vec<ElementId>>,
    membership: Cell<u64>,
    prepared: Cell<Option<(u64, u64, u64)>>,
    filtered_at: Cell<Option<FilterInputs>>,
    pub view: View,
    pub filtered: State<Vec<T>>,
    pub selected_values: State<Vec<T>>,
    pub active: StateCell<Option<ElementId>>,
    pub input: Cell<Option<ElementId>>,
    pub input_disclosure: Cell<Option<ElementId>>,
    pub editor: RefCell<Option<(ElementId, Weak<crate::text_field::Editor>)>>,
    pub list: Cell<Option<ElementId>>,
    pub popup: Cell<Option<ElementId>>,
    pub popup_present: Cell<bool>,
    pub anchor: StateCell<Option<crate::anchored::AnchorRect>>,
    pub input_inside_popup: StateCell<bool>,
    pub trigger: Cell<Option<ElementId>>,
    pub trigger_anchor: StateCell<Option<crate::anchored::AnchorRect>>,
    pub input_anchor: StateCell<Option<crate::anchored::AnchorRect>>,
    pub input_visible: Cell<bool>,
    focus: RefCell<Option<focus::Intent>>,
    focus_transition: Cell<Option<focus::Transition>>,
    pub materialize: Cell<bool>,
    pub fieldset: crate::fieldset::Reading,
    direction: DirectionReading,
    pub(super) form_owner: crate::form::ControlOwner,
    form_focus: Cell<Option<ElementId>>,
    pending_navigation: Cell<Option<bool>>,
    pending_enter: Cell<Option<keyboard::PendingEnter>>,
    keyboard_confirmation: RefCell<Option<keyboard::Confirmation<T>>>,
    pending_autofill: RefCell<Option<autofill::Request>>,
    pending_reveal: Cell<Option<ElementId>>,
    query_changed: Cell<bool>,
    query_changed_after_open: Cell<bool>,
    close_query: State<Option<String>>,
    opening: Cell<bool>,
    pending_editor: Cell<bool>,
    last_value: Cell<Option<u64>>,
    bindings: Bindings,
    redraw: Rc<Cell<bool>>,
}
pub(super) struct Model<T: Clone + PartialEq + 'static>(pub Rc<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for Model<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub struct ComboboxContext<T: Clone + PartialEq + 'static = String>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for ComboboxContext<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: Clone + PartialEq + 'static> ComboboxContext<T> {
    pub(super) fn same_owner(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
    pub(super) fn model(&self) -> anyhow::Result<Model<T>> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Combobox context has retired"))
    }
    pub fn state(&self) -> anyhow::Result<ComboboxState<T>> {
        Ok(self.model()?.config()?.state)
    }
    pub fn open(&self) -> anyhow::Result<bool> {
        self.model()?
            .request_open(true, ComboboxChangeReason::None, None)
    }
    pub fn close(&self) -> anyhow::Result<bool> {
        self.model()?
            .request_open(false, ComboboxChangeReason::None, None)
    }
    /// Complete the close immediately, including during an exit animation.
    ///
    /// With manual unmount enabled, an ordinary exit retains the popup until
    /// this action is called. An open popup keeps its logical open state.
    pub fn unmount(&self) -> anyhow::Result<()> {
        self.model()?.unmount_popup()
    }

    pub fn filtered_items(&self) -> anyhow::Result<State<Vec<T>>> {
        Ok(self.model()?.0.filtered.clone())
    }
    pub fn active_item(&self) -> anyhow::Result<Option<T>> {
        let model = self.model()?;
        Ok(model.active_node().and_then(|n| n.value()))
    }
    pub fn clear(&self) -> anyhow::Result<bool> {
        self.model()?.clear(ComboboxChangeReason::ClearPress, None)
    }
}
struct Lease<T: Clone + PartialEq + 'static>(Model<T>);
impl<T: Clone + PartialEq + 'static> Drop for Lease<T> {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            owner: root.id(),
            scope: ctx.tree.scope().clone(),
            generation: Cell::new(0),
            epoch: Cell::new(0),
            command: Cell::new(0),
            configuration: RefCell::new(None),
            nodes: RefCell::new(HashMap::new()),
            order: RefCell::new(Vec::new()),
            membership: Cell::new(0),
            prepared: Cell::new(None),
            filtered_at: Cell::new(None),
            view: View::default(),
            filtered: State::new(Vec::new()),
            selected_values: State::new(Vec::new()),
            active: StateCell::new(None),
            input: Cell::new(None),
            input_disclosure: Cell::new(None),
            editor: RefCell::new(None),
            list: Cell::new(None),
            popup: Cell::new(None),
            popup_present: Cell::new(false),
            anchor: StateCell::new(None),
            input_inside_popup: StateCell::new(true),
            trigger: Cell::new(None),
            trigger_anchor: StateCell::new(None),
            input_anchor: StateCell::new(None),
            input_visible: Cell::new(false),
            focus: RefCell::new(None),
            focus_transition: Cell::new(None),
            materialize: Cell::new(false),
            fieldset: crate::fieldset::Reading::new(ctx, root)?,
            direction: use_direction(ctx, root)?,
            form_owner: crate::form::ControlOwner::new(ctx, root.id()),
            form_focus: Cell::new(None),
            pending_navigation: Cell::new(None),
            pending_enter: Cell::new(None),
            keyboard_confirmation: RefCell::new(None),
            pending_autofill: RefCell::new(None),
            pending_reveal: Cell::new(None),
            query_changed: Cell::new(false),
            query_changed_after_open: Cell::new(false),
            close_query: State::new(None),
            opening: Cell::new(false),
            pending_editor: Cell::new(false),
            last_value: Cell::new(None),
            bindings: Bindings::default(),
            redraw: root.get_base().get_redraw_signal(),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Combobox belongs to another window"
        );
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Combobox has retired"
        );
        Ok(())
    }
    pub fn validate_part(&self, ctx: &BuildContext, part: &impl Widget) -> anyhow::Result<()> {
        self.validate(ctx)?;
        // Root IDs are only unique inside one window. A newly attached host has no
        // pre-existing Owner lease, so validate the actual native scene identity as well.
        anyhow::ensure!(
            Rc::ptr_eq(&self.0.redraw, &part.get_base().get_redraw_signal()),
            "Combobox part belongs to another window"
        );
        Ok(())
    }
    pub fn context(&self) -> ComboboxContext<T> {
        ComboboxContext(Rc::downgrade(&self.0))
    }
    pub fn config(&self) -> anyhow::Result<Configuration<T>> {
        self.0
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Combobox is not configured"))
    }
    pub fn generation(&self) -> u64 {
        self.0.generation.get()
    }
    pub fn valid(&self, generation: u64) -> bool {
        self.0.alive.get() && self.generation() == generation
    }
    pub fn invalidate(&self) {
        self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
        self.0.prepared.set(None);
        self.0.redraw.set(true);
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &ComboboxState<T>,
        events: ComboboxEvents<T>,
        items: Option<&State<Vec<T>>>,
        locale: Option<&str>,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        let filter = StringFilter::new(locale)?;
        self.0.bindings.clear();
        self.0.generation.set(self.generation().wrapping_add(1));
        self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            events,
            items: items.cloned(),
            filter,
        }));
        self.0
            .fieldset
            .bind_control_disabled(&self.0.bindings, &state.disabled);
        self.0.last_value.set(Some(state.value.revision()));
        self.0.active.set(None);
        self.0.pending_navigation.set(None);
        self.0.pending_enter.set(None);
        self.0.keyboard_confirmation.take();
        self.0.pending_autofill.take();
        self.0.pending_reveal.set(None);
        self.0.form_focus.set(None);
        self.0.focus_transition.set(None);
        self.0.pending_editor.set(false);
        self.0.query_changed_after_open.set(false);
        self.0.close_query.set_if_changed(None);
        let generation = self.generation();
        let watch = self.context();
        let observer = state.value.watch(move || {
            if let Ok(m) = watch.model()
                && m.valid(generation)
            {
                m.invalidate();
            }
        });
        self.0.bindings.on_retire(move || drop(observer));
        let watch = self.context();
        let reporter = ctx.error_reporter();
        let observer = state.input_value.watch(move || {
            if let Ok(m) = watch.model()
                && m.valid(generation)
            {
                m.invalidate();
                if m.0.pending_editor.replace(false)
                    && let Err(error) = m.after_editor_input()
                {
                    reporter.report(error);
                }
            }
        });
        self.0.bindings.on_retire(move || drop(observer));
        if let Some(items) = items {
            let watch = self.context();
            let observer = items.watch(move || {
                if let Ok(m) = watch.model()
                    && m.valid(generation)
                {
                    m.invalidate();
                }
            });
            self.0.bindings.on_retire(move || drop(observer));
        }
        macro_rules! watch {($($field:ident),*)=>{$(let c=self.context();self.0.bindings.watch(&state.$field,move|_|{if let Ok(m)=c.model(){m.invalidate();}});)*}}
        let exit = if state.manual_unmount {
            PopupExit::Retain
        } else {
            PopupExit::Automatic
        };
        if state.open.get_val() || self.0.view.exit.get_val() != PopupExit::Released {
            self.0.view.exit.set_if_changed(exit);
        }
        let c = self.context();
        self.0.bindings.watch(&state.open, move |open| {
            if let Ok(model) = c.model() {
                // Observe authoritative close boundaries, including close/reopen before a frame.
                if open {
                    model.0.view.exit.set_if_changed(exit);
                } else {
                    model.0.pending_navigation.set(None);
                    model.0.pending_enter.set(None);
                    model.0.pending_reveal.set(None);
                }
                model.invalidate();
            }
        });
        watch!(
            disabled,
            read_only,
            required,
            invalid,
            open_on_input_click,
            auto_highlight,
            loop_focus,
            grid,
            highlight_item_on_hover,
            keep_highlight,
            modal,
            inline,
            limit
        );
        self.invalidate();
        Ok(())
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.bindings.clear();
        self.0.configuration.take();
        self.0.filtered.set(Vec::new());
        self.0.selected_values.set(Vec::new());
        self.0.nodes.borrow_mut().clear();
        self.0.active.set(None);
        self.0.anchor.set(None);
        self.0.input.set(None);
        self.0.input_disclosure.set(None);
        self.0.editor.take();
        self.0.trigger.set(None);
        self.0.trigger_anchor.set(None);
        self.0.input_anchor.set(None);
        self.0.focus.take();
        self.0.form_focus.set(None);
        self.0.pending_navigation.set(None);
        self.0.pending_enter.set(None);
        self.0.keyboard_confirmation.take();
        self.0.pending_autofill.take();
        self.0.pending_reveal.set(None);
        self.0.view.open.set(false);
        self.0.view.disabled.set(true);
        self.0.view.retired.set(true);
    }
    fn registered_members(&self) -> Vec<Node<T>> {
        let nodes = self.0.nodes.borrow();
        self.0
            .order
            .borrow()
            .iter()
            .filter_map(|id| nodes.get(id)?.upgrade())
            .filter(|n| n.alive.get())
            .map(Node)
            .collect()
    }
    pub fn members(&self) -> Vec<Node<T>> {
        self.registered_members()
            .into_iter()
            .filter(|n| n.0.visible.get_val())
            .collect()
    }
    pub fn active_node(&self) -> Option<Node<T>> {
        let id = self.0.active.get_val()?;
        self.0
            .nodes
            .borrow()
            .get(&id)?
            .upgrade()
            .filter(|n| n.alive.get())
            .map(Node)
    }
    pub fn set_active(
        &self,
        id: Option<ElementId>,
        reason: ComboboxChangeReason,
        source: Option<gfx_ui::interaction::component_event::ActivationSource>,
    ) -> anyhow::Result<()> {
        self.publish_active(id, reason, source, false)
    }

    fn publish_active(
        &self,
        id: Option<ElementId>,
        reason: ComboboxChangeReason,
        source: Option<gfx_ui::interaction::component_event::ActivationSource>,
        repeat: bool,
    ) -> anyhow::Result<()> {
        // Pointer highlighting leaves the current scroll position intact, even for a clipped row.
        let reveal = id.filter(|_| reason != ComboboxChangeReason::Pointer);
        if self.0.pending_reveal.replace(reveal) != reveal && reveal.is_some() {
            self.0.redraw.set(true);
        }
        let changed = self.0.active.get_val() != id;
        if !changed && (!repeat || id.is_none()) {
            return Ok(());
        }
        let config = self.config()?;
        let value = id
            .and_then(|id| self.0.nodes.borrow().get(&id).and_then(Weak::upgrade))
            .and_then(|n| Node(n).value());
        if changed {
            self.0.active.set(id);
            self.invalidate();
        }
        if let Some(callback) = config.events.on_item_highlighted {
            let index = id.and_then(|id| self.members().iter().position(|node| node.id() == id));
            callback(
                value.as_ref(),
                ComboboxHighlightDetails {
                    index,
                    reason,
                    source,
                },
            )?;
        }
        Ok(())
    }
    pub fn take_pending_reveal(&self, list: ElementId) -> Option<ElementId> {
        if self.0.list.get() != Some(list) || !self.0.view.open.get_val() {
            return None;
        }
        self.0.pending_reveal.take()
    }

    /// A chip receives the native key before its requested focus transfer is dispatched.
    /// Insert through the actual editor transaction: publishing query State directly loses undo.
    pub fn insert_editor_text(&self, text: &str) -> anyhow::Result<bool> {
        if !self.config()?.state.available() {
            return Ok(false);
        }
        let current = self.0.editor.borrow().clone();
        let editor = current
            .filter(|(id, _)| Some(*id) == self.0.input.get())
            .and_then(|(_, e)| e.upgrade());
        editor.map_or(Ok(false), |editor| {
            editor.insert(text, crate::text_field::TextChangeReason::Input)
        })
    }
    pub fn input_target(&self) -> gfx_ui::semantics::SemanticTarget {
        let c = self.context();
        gfx_ui::semantics::SemanticTarget::computed(move || {
            c.model().ok().and_then(|m| m.0.input.get())
        })
    }
    pub fn control_targets(&self) -> gfx_ui::semantics::SemanticTargets {
        let c = self.context();
        gfx_ui::semantics::SemanticTargets::computed(move || {
            c.model()
                .ok()
                .filter(|m| m.0.view.open.get_val())
                .and_then(|m| m.0.list.get())
                .into_iter()
                .collect()
        })
    }
    pub fn active_descendant(&self) -> gfx_ui::semantics::SemanticTarget {
        let c = self.context();
        gfx_ui::semantics::SemanticTarget::computed(move || {
            c.model()
                .ok()
                .filter(|m| m.0.view.open.get_val())
                .and_then(|m| m.0.active.get_val())
        })
    }
}
