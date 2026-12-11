//! One window-owned collection; callbacks run without collection/configuration borrows.
mod accessibility;
mod collection;
mod focus;
mod geometry;
mod navigation;
mod navigation_state;
mod node;
mod pointer;
mod reconcile;
mod selection;
#[cfg(test)]
mod tests;
mod typing;
use super::{
    SelectChangeEvent, SelectChangeReason, SelectEvents, SelectSelection, SelectState,
    final_focus::CloseFocus,
    transition::{ExitCompletion, Status, Transition},
};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger, Widget},
    ids::ElementId,
    interaction::component_event::ActivationSource,
    layout::LayoutTreeScope,
    var::{State, StateCell},
};
pub(super) use navigation::has_layout;
pub(super) use node::Node;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
#[derive(Clone, Default)]
pub(super) struct View {
    pub open: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub required: StateCell<bool>,
    pub modal: StateCell<bool>,
    pub manual_unmount: StateCell<bool>,
    pub multiple: StateCell<bool>,
    pub text: State<String>,
    pub empty: StateCell<bool>,
    pub show_placeholder: StateCell<bool>,
    pub authored_value: State<Option<String>>,
    pub popup_focus_visible: StateCell<bool>,
    pub popup_side: StateCell<Option<super::Side>>,
}
struct Configuration<T: Clone + PartialEq + 'static> {
    state: SelectState<T>,
    events: SelectEvents<T>,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum CloseCallbackRelease {
    #[default]
    Inactive,
    AwaitingRequest,
    Requested,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum PopupRelease {
    ReturnFocus(ElementId),
    Remove(ElementId),
}
impl PopupRelease {
    fn popup(self) -> ElementId {
        match self {
            Self::ReturnFocus(popup) | Self::Remove(popup) => popup,
        }
    }
}
pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    alive: Cell<bool>,
    owner: ElementId,
    scope: LayoutTreeScope,
    generation: Cell<u64>,
    command: Cell<u64>,
    configuration: RefCell<Option<Configuration<T>>>,
    nodes: RefCell<HashMap<ElementId, Weak<node::Entry<T>>>>,
    order: RefCell<Vec<ElementId>>,
    membership: Cell<u64>,
    structure: Cell<Option<(u64, u64)>>,
    epoch: Cell<u64>,
    prepared: Cell<Option<(u64, u64, u64)>>,
    pub view: View,
    transition: Transition,
    popup_release: Cell<Option<PopupRelease>>,
    release_frame: FrameCallbackTrigger,
    close_callback_release: Cell<CloseCallbackRelease>,
    completed_popup: Cell<Option<(ElementId, u64)>>,
    pub active: StateCell<Option<ElementId>>,
    active_slot: Cell<Option<usize>>,
    registrations: RefCell<Vec<Weak<node::Entry<T>>>>,
    focus_visible: Cell<bool>,
    pointer_navigation: Cell<bool>,
    index_snapshot: Cell<Option<(u64, u64, bool, bool)>>,
    reveal: Cell<Option<ElementId>>,
    focus_request: Cell<Option<ElementId>>,
    selected_index: Cell<Option<usize>>,
    initial_value: RefCell<Option<SelectSelection<T>>>,
    member_count: Cell<usize>,
    pub force_mount: StateCell<bool>,
    previous_open: Cell<bool>,
    opening_pointer: Cell<Option<gfx_ui::interaction::PointerDevice>>,
    close_focus: Cell<CloseFocus>,
    opening_last: Cell<bool>,
    needs_initial: Cell<bool>,
    pub trigger: Cell<Option<ElementId>>,
    anchor: StateCell<Option<crate::anchored::AnchorRect>>,
    value_text: StateCell<Option<crate::anchored::AnchorRect>>,
    value_owner: Cell<Option<ElementId>>,
    value_state: RefCell<Option<State<super::SelectValueState<T>>>>,
    bindings: Bindings,
    fieldset: crate::fieldset::Reading,
    redraw: Rc<Cell<bool>>,
    typing: RefCell<typing::Typeahead>,
    gesture: RefCell<super::gesture::Gesture>,
    trigger_pointer: RefCell<Option<pointer::TriggerPointer>>,
    item_buttons: RefCell<Option<gfx_ui::interaction::PointerButtonObserver>>,
    mouse_press: RefCell<Option<pointer::MousePress<T>>>,
    popup: Cell<Option<ElementId>>,
    list: Cell<Option<ElementId>>,
    popup_aligned: Cell<bool>,
}
pub(super) struct Model<T: Clone + PartialEq + 'static>(Rc<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for Model<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub struct SelectContext<T: Clone + PartialEq + 'static = String>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for SelectContext<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Lease<T: Clone + PartialEq + 'static>(Model<T>);
impl<T: Clone + PartialEq + 'static> Drop for Lease<T> {
    fn drop(&mut self) {
        self.0.retire()
    }
}
impl<T: Clone + PartialEq + 'static> SelectContext<T> {
    pub(super) fn model(&self) -> anyhow::Result<Model<T>> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Select context has retired"))
    }
    pub fn state(&self) -> anyhow::Result<SelectState<T>> {
        self.model()?.state()
    }
    /// Effective disability of Root's hidden native inputs, independently of the trigger.
    pub fn input_disabled(&self) -> anyhow::Result<bool> {
        let model = self.model()?;
        Ok(model.state()?.disabled.get_val() || model.inherited_input_disabled())
    }
    pub fn open(&self) -> anyhow::Result<bool> {
        self.model()?
            .request_open(true, SelectChangeReason::None, None)
    }
    pub fn close(&self) -> anyhow::Result<bool> {
        self.model()?
            .request_open(false, SelectChangeReason::None, None)
    }
    /// Release a consumer-managed exit and report its completed close.
    pub fn unmount(&self) -> anyhow::Result<()> {
        self.model()?.unmount_popup()
    }
    pub fn displayed_value(&self) -> anyhow::Result<State<String>> {
        Ok(self.model()?.0.view.text.clone())
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let redraw = root.get_base().get_redraw_signal();
        let release_redraw = redraw.clone();
        let release_frame = ctx.frame_callback(root.id(), move || {
            release_redraw.set(true);
            Ok(())
        })?;
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            owner: root.id(),
            scope: ctx.tree.scope().clone(),
            generation: Cell::new(0),
            command: Cell::new(0),
            configuration: RefCell::default(),
            nodes: RefCell::default(),
            order: RefCell::default(),
            membership: Cell::new(0),
            structure: Cell::new(None),
            epoch: Cell::new(0),
            prepared: Cell::new(None),
            view: View::default(),
            transition: Transition::new(ctx, root.id(), ExitCompletion::Motion)?,
            popup_release: Cell::new(None),
            release_frame,
            close_callback_release: Cell::default(),
            completed_popup: Cell::new(None),
            active: StateCell::new(None),
            active_slot: Cell::new(None),
            registrations: RefCell::default(),
            focus_visible: Cell::new(false),
            pointer_navigation: Cell::new(true),
            index_snapshot: Cell::new(None),
            reveal: Cell::new(None),
            focus_request: Cell::new(None),
            selected_index: Cell::new(None),
            initial_value: RefCell::new(None),
            member_count: Cell::new(0),
            force_mount: StateCell::new(false),
            previous_open: Cell::new(false),
            opening_pointer: Cell::new(None),
            close_focus: Cell::default(),
            opening_last: Cell::new(false),
            needs_initial: Cell::new(false),
            trigger: Cell::new(None),
            anchor: StateCell::new(None),
            value_text: StateCell::new(None),
            value_owner: Cell::new(None),
            value_state: RefCell::new(None),
            bindings: Bindings::default(),
            fieldset: crate::fieldset::Reading::new(ctx, root)?,
            redraw,
            typing: RefCell::default(),
            gesture: RefCell::default(),
            trigger_pointer: RefCell::default(),
            item_buttons: RefCell::default(),
            mouse_press: RefCell::default(),
            popup: Cell::new(None),
            list: Cell::new(None),
            popup_aligned: Cell::new(false),
        }));
        model.register_item_buttons(ctx)?;
        let lease = Lease(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn context(&self) -> SelectContext<T> {
        SelectContext(Rc::downgrade(&self.0))
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Select root has retired"
        );
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Select context belongs to another window"
        );
        Ok(())
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &SelectState<T>,
        events: SelectEvents<T>,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        let comparison_changed = self.0.configuration.borrow().as_ref().is_some_and(|old| {
            !Rc::ptr_eq(&old.state.equal, &state.equal)
                || old.state.null_value() != state.null_value()
        });
        if comparison_changed {
            self.invalidate_registration();
        }
        if self.0.initial_value.borrow().is_none() {
            self.0
                .initial_value
                .replace(Some(state.value.get_ref().clone()));
        }
        self.0.bindings.clear();
        self.0.reveal.set(None);
        self.0.focus_request.set(None);
        self.cancel_pointer();
        self.cancel_opening_release();
        self.0.close_focus.set(CloseFocus::default());
        self.0.gesture.replace(super::gesture::Gesture::default());
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        let old = self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            events,
        }));
        if old.is_none() {
            self.0.transition.initialize(state.open.get_val());
        }
        drop(old);
        self.0
            .view
            .manual_unmount
            .set_if_changed(state.manual_unmount);
        self.0
            .fieldset
            .bind_control_disabled(&self.0.bindings, &state.disabled);
        let weak = self.context();
        let generation = self.0.generation.get();
        let watch = state.value.watch(move || {
            if let Ok(m) = weak.model()
                && m.0.generation.get() == generation
            {
                if m.0.view.manual_unmount.get_val()
                    && let Ok(state) = m.state()
                    && m.0.initial_value.borrow().as_ref() != Some(&*state.value.get_ref())
                {
                    m.force_mount();
                } else {
                    m.invalidate();
                }
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        if let Some(items) = &state.items {
            let context = self.context();
            let watch = items.watch(move || {
                if let Ok(model) = context.model()
                    && model.generation() == generation
                {
                    model.invalidate();
                }
            });
            self.0.bindings.on_retire(move || drop(watch));
        }
        for (source, target) in [
            (&state.open, &self.0.view.open),
            (&state.disabled, &self.0.view.disabled),
            (&state.read_only, &self.0.view.read_only),
            (&state.invalid, &self.0.view.invalid),
            (&state.required, &self.0.view.required),
            (&state.modal, &self.0.view.modal),
        ] {
            let target = target.clone();
            let open = self.0.view.open.clone();
            let weak = self.context();
            self.0.bindings.watch(source, move |v| {
                let was_open = open.get_val();
                target.set_if_changed(v);
                if let Ok(m) = weak.model() {
                    let open = open.get_val();
                    if was_open && !open {
                        m.0.opening_pointer.set(None);
                    } else if !was_open && open {
                        m.0.close_focus.set(CloseFocus::default());
                        m.0.popup_release.set(None);
                        m.0.release_frame.cancel();
                    }
                    m.0.transition.observe(open, m.0.popup.get().is_some());
                    m.sync_open(open);
                    if !m.state().is_ok_and(|s| s.available()) {
                        m.cancel_pointer();
                        m.cancel_opening_release();
                    }
                    m.invalidate()
                }
            });
        }
        let side = self.0.view.popup_side.clone();
        self.0.bindings.watch(&self.popup_status(), move |status| {
            if !status.mounted() {
                side.set_if_changed(None);
            }
        });
        self.invalidate();
        Ok(())
    }
    pub fn state(&self) -> anyhow::Result<SelectState<T>> {
        self.0
            .configuration
            .borrow()
            .as_ref()
            .map(|c| c.state.clone())
            .ok_or_else(|| anyhow::anyhow!("Select is not configured"))
    }
    pub(super) fn sync_open(&self, open: bool) {
        self.0
            .gesture
            .borrow_mut()
            .sync_open(open, std::time::Instant::now());
        let enabled = open && self.state().is_ok_and(|state| state.available());
        self.observe_item_buttons(enabled);
        self.observe_pointer_navigation(enabled);
        if !open {
            self.0.mouse_press.take();
            self.0.reveal.set(None);
            self.0.focus_request.set(None);
            self.observe_pointer(false);
            self.0.popup_aligned.set(false);
        }
    }
    pub fn inherited_input_disabled(&self) -> bool {
        self.0.fieldset.is_disabled()
    }
    pub fn input_scope_revision(&self) -> u64 {
        self.0.fieldset.source().revision()
    }
    pub fn generation(&self) -> u64 {
        self.0.generation.get()
    }
    pub fn view(&self) -> View {
        self.0.view.clone()
    }
    pub fn opened_by_touch(&self) -> bool {
        self.0.opening_pointer.get() == Some(gfx_ui::interaction::PointerDevice::Touch)
    }
    pub fn close_focus(&self) -> CloseFocus {
        self.0.close_focus.get()
    }
    pub(super) fn popup_status(&self) -> StateCell<Status> {
        self.0.transition.status()
    }
    pub(super) fn manual_exit_retains_popup(&self) -> bool {
        self.0.view.manual_unmount.get_val()
            && !self.0.view.open.get_val()
            && self.0.transition.status().get_val().mounted()
    }
    pub(super) fn sample_popup_phase(
        &self,
        popup: ElementId,
        ready: bool,
        progress: f32,
    ) -> anyhow::Result<()> {
        let open = &self.0.view.open;
        let active = open.get_val();
        let revision = open.revision();
        let status = self.0.transition.status().get_val();
        if self.0.popup.get() != Some(popup) || status.active() != active {
            // A Motion sample can run synchronously before the corresponding phase is published.
            return Ok(());
        }
        if active && ready {
            // The root can open before its lazy Portal is ready for a native frame.
            self.0.transition.presented();
            if progress != 1. {
                return Ok(());
            }
        } else if !active && status.mounted() && progress == 0. {
            if self.0.view.manual_unmount.get_val() {
                self.0.transition.hold_exit();
                return Ok(());
            }
            self.0.transition.finish_exit();
        } else {
            return Ok(());
        }
        // One completion belongs to the mounted popup and its committed open-state revision.
        // Reversal creates a new revision even if the value matches the last completed phase.
        let completion = Some((popup, revision));
        if open.revision() == revision
            && self.0.popup.get() == Some(popup)
            && self.0.completed_popup.replace(completion) != completion
        {
            self.complete(active)?;
        }
        Ok(())
    }
    pub fn invalidate(&self) {
        if self.0.alive.get() {
            self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
            self.0.redraw.set(true)
        }
    }
    pub fn force_mount(&self) {
        self.0.force_mount.set_if_changed(true);
        self.invalidate()
    }
    pub fn wants_content(&self) -> bool {
        self.0.force_mount.get_val() || self.0.view.open.get_val()
    }
    pub(super) fn finish_release_focus(&self, popup: ElementId) {
        if self.0.popup_release.get() == Some(PopupRelease::ReturnFocus(popup)) {
            self.0.popup_release.set(Some(PopupRelease::Remove(popup)));
            // Focus can finish after the owning slot has already prepared this frame.
            // Reserve its next prepare even when Preserve leaves no subsequent focus event.
            self.0.release_frame.request();
        }
    }
    pub(super) fn take_content_release(&self) -> bool {
        let Some(PopupRelease::Remove(popup)) = self.0.popup_release.get() else {
            return false;
        };
        self.0.popup_release.set(None);
        self.0.release_frame.cancel();
        !self.0.view.open.get_val() && self.0.popup.get() == Some(popup)
    }
    pub(super) fn retire_content_members(&self) {
        // An explicit whole-Popup teardown is not an item removal from the active collection.
        self.0.member_count.set(0);
        self.0.index_snapshot.set(None);
        self.0.selected_index.set(None);
        self.invalidate_registration();
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.bindings.clear();
        self.cancel_pointer();
        self.observe_pointer_navigation(false);
        self.cancel_opening_release();
        self.observe_item_buttons(false);
        // Parts may be retained outside the zero-footprint owner. Retiring the root must
        // withdraw their interaction and visible state as well as releasing callbacks.
        self.0.view.disabled.set(true);
        self.0.view.open.set(false);
        self.0.transition.reset();
        self.0.view.popup_side.set_if_changed(None);
        self.0.view.text.set(String::new());
        self.0.view.empty.set(true);
        self.0.view.show_placeholder.set(true);
        self.0.view.authored_value.set(None);
        let value_state = self.0.value_state.borrow_mut().take();
        if let Some(value_state) = value_state {
            value_state.set_if_changed(super::SelectValueState::default());
        }
        self.0.view.popup_focus_visible.set(false);
        self.0.view.multiple.set(false);
        self.0.list.set(None);
        self.0.registrations.borrow_mut().clear();
        let nodes = std::mem::take(&mut *self.0.nodes.borrow_mut());
        for weak in nodes.values() {
            if let Some(node) = weak.upgrade() {
                Node(node).retire()
            }
        }
        let old = self.0.configuration.take();
        let initial = self.0.initial_value.take();
        drop(old);
        drop(initial);
        self.0.order.borrow_mut().clear();
        self.0.trigger.set(None);
    }
}
