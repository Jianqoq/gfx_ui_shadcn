//! Window-owned navigation and opening policy shared by menubar triggers and menu popups.
use super::{
    DropdownMenuContext,
    model::{EntryFocus, Model, OpeningPress, step},
};
use crate::{
    bindings::Bindings,
    dialog::{DialogChangeReason, DialogModal},
    direction::Direction,
    owner::Owner,
    separator::Orientation,
};
use gfx_ui::{
    build::{BuildContext, InteractionHandle, Widget},
    ids::ElementId,
    input::{Key, NamedKey},
    interaction::component_event::ActivationSource,
    scene::focus_scope::{FocusScopeInitialFocus, FocusScopeOptions, FocusScopeReturnFocus},
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    time::Instant,
};

#[derive(Clone)]
pub struct MenubarState {
    pub orientation: StateCell<Orientation>,
    pub modal: StateCell<bool>,
    pub disabled: StateCell<bool>,
    /// The source's optional translucent recipe. The stock installation is opaque.
    pub translucent: StateCell<bool>,
}
impl Default for MenubarState {
    fn default() -> Self {
        Self {
            orientation: StateCell::new(Orientation::Horizontal),
            modal: StateCell::new(true),
            disabled: StateCell::new(false),
            translucent: StateCell::new(false),
        }
    }
}

struct Member {
    id: ElementId,
    interaction: InteractionHandle,
    available: StateCell<bool>,
    menu: DropdownMenuContext,
}

#[derive(Default)]
struct Members {
    by_id: HashMap<ElementId, Rc<Member>>,
    order: Vec<Rc<Member>>,
    generation: Option<u64>,
}

/// Identifies one mounted bar without retaining the bar or its menu roots.
#[derive(Clone)]
pub struct MenubarContext(Weak<Bar>);
impl MenubarContext {
    pub(crate) fn model(&self) -> Option<Rc<Bar>> {
        self.0.upgrade()
    }

    pub(crate) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Rc<Bar>> {
        let bar = self
            .model()
            .ok_or_else(|| anyhow::anyhow!("Menubar has retired"))?;
        bar.owner.validate(ctx)?;
        Ok(bar)
    }

    pub fn active_trigger(&self) -> Option<ElementId> {
        self.model()?
            .current_menu()?
            .dialog
            .state()
            .ok()?
            .trigger
            .get_val()
    }

    pub fn has_open_menu(&self) -> bool {
        self.model().is_some_and(|bar| bar.current_menu().is_some())
    }
}

pub(crate) struct Bar {
    pub id: ElementId,
    owner: Owner,
    pub direction: StateCell<Direction>,
    pub orientation: StateCell<Orientation>,
    pub modal: StateCell<DialogModal>,
    pub disabled: StateCell<bool>,
    pub translucent: StateCell<bool>,
    pub submenu_open: StateCell<bool>,
    loop_focus: Cell<bool>,
    tab_stop: Cell<Option<ElementId>>,
    members: RefCell<Members>,
    active: RefCell<Option<DropdownMenuContext>>,
    press: OpeningPress,
    pointer_scope: Cell<bool>,
}
impl Bar {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        direction: StateCell<Direction>,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let bar = Rc::new(Self {
            id: root.id(),
            owner: Owner::new(ctx, root, "Menubar")?,
            direction,
            orientation: StateCell::new(Orientation::Horizontal),
            modal: StateCell::new(DialogModal::Modal),
            disabled: StateCell::new(false),
            translucent: StateCell::new(false),
            submenu_open: StateCell::new(false),
            loop_focus: Cell::new(true),
            tab_stop: Cell::new(None),
            members: RefCell::default(),
            active: RefCell::default(),
            press: OpeningPress::default(),
            pointer_scope: Cell::new(false),
        });
        // A held pointer can cross to another top-level menu. One observer per bar
        // follows that handoff and delivers a click to the live release hit.
        let owner = bar.context();
        bar.press.bind(ctx, bar.id, move |event| {
            if let Some(bar) = owner.model()
                && let Some((id, started)) = bar.press.take_release(event.change)
                && let Some(member) = bar.member(id)
                && let Some(menu) = bar.current_menu()
            {
                let bounds = member
                    .menu
                    .model()
                    .and_then(|source| source.dialog.active_trigger_bounds(id));
                menu.finish_release(event, bar.id, bounds, started.elapsed())?;
            }
            Ok(())
        })?;
        Ok(bar)
    }

    pub fn context(self: &Rc<Self>) -> MenubarContext {
        MenubarContext(Rc::downgrade(self))
    }

    pub fn configure(
        &self,
        ctx: &BuildContext,
        bindings: &Bindings,
        state: &MenubarState,
        loop_focus: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        bindings.clear();
        self.loop_focus.set(loop_focus);
        batch(|| {
            let value = self.orientation.clone();
            bindings.watch(&state.orientation, move |orientation| {
                value.set_if_changed(orientation)
            });
            let value = self.modal.clone();
            bindings.watch(&state.modal, move |modal| {
                value.set_if_changed(if modal {
                    DialogModal::Modal
                } else {
                    DialogModal::NonModal
                });
            });
            let value = self.disabled.clone();
            bindings.watch(&state.disabled, move |disabled| {
                value.set_if_changed(disabled)
            });
            let value = self.translucent.clone();
            bindings.watch(&state.translucent, move |translucent| {
                value.set_if_changed(translucent)
            });
        });
        Ok(())
    }

    pub fn prepare(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.refresh(ctx)?;
        // Replacing a modal pointer boundary cancels held presses. The bar owns
        // one boundary through sibling switches. Each popup still owns its focus,
        // outside dismissal and return target.
        let modal = self.submenu_open.get_val() && self.modal.get_val() == DialogModal::Modal;
        if modal && !self.pointer_scope.get() {
            let options = FocusScopeOptions {
                trap_focus: false,
                restrict_focus_requests: false,
                block_background_pointer: true,
                pointer_passthrough: Some(self.id),
                isolate_semantics: false,
                initial_focus: FocusScopeInitialFocus::Preserve,
                tab_anchor: None,
                return_focus: FocusScopeReturnFocus::None,
                dismiss_on_escape: false,
                dismiss_on_focus_out: false,
            };
            self.pointer_scope
                .set(ctx.activate_focus_scope_with_options(self.id, options));
        } else if !modal && self.pointer_scope.replace(false) {
            ctx.deactivate_focus_scope(self.id);
        }
        Ok(())
    }

    pub fn register(
        self: &Rc<Self>,
        ctx: &BuildContext,
        widget: &impl Widget,
        menu: DropdownMenuContext,
        available: StateCell<bool>,
        bindings: &Bindings,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let id = widget.id();
        let member = Rc::new(Member {
            id,
            interaction: widget.interaction_handle(),
            available: available.clone(),
            menu,
        });
        member.interaction.set_tab_stop(false);
        {
            let mut members = self.members.borrow_mut();
            members.by_id.insert(id, member.clone());
            members.generation = None;
        }
        let context = self.context();
        let lease = Rc::downgrade(&member);
        bindings.on_retire(move || {
            if let Some(bar) = context.model() {
                let mut members = bar.members.borrow_mut();
                if members
                    .by_id
                    .get(&id)
                    .is_some_and(|row| Rc::downgrade(row).ptr_eq(&lease))
                {
                    if let Some(row) = members.by_id.remove(&id) {
                        row.interaction.set_tab_stop(false);
                    }
                    members.generation = None;
                    bar.press.retire_trigger(id);
                    bar.select_tab_stop(&members);
                }
            }
        });
        let context = self.context();
        bindings.watch(&available, move |_| {
            if let Some(bar) = context.model() {
                bar.select_tab_stop(&bar.members.borrow());
            }
        });
        self.refresh(ctx)?;
        Ok(())
    }

    fn refresh(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let mut members = self.members.borrow_mut();
        let generation = ctx.tree.structure_generation();
        if members.generation == Some(generation) {
            return Ok(());
        }
        members.order.clear();
        let mut pending: Vec<_> = ctx.tree.node(self.id)?.child_ids().collect();
        pending.reverse();
        while let Some(id) = pending.pop() {
            if let Some(member) = members.by_id.get(&id) {
                let member = member.clone();
                members.order.push(member);
            } else {
                let start = pending.len();
                pending.extend(ctx.tree.node(id)?.child_ids());
                pending[start..].reverse();
            }
        }
        members.generation = Some(generation);
        self.select_tab_stop(&members);
        drop(members);
        // A removed menu can retire without emitting an open-change notification.
        self.submenu_open
            .set_if_changed(self.current_menu().is_some());
        Ok(())
    }

    fn select_tab_stop(&self, members: &Members) {
        let available =
            |row: &&Rc<Member>| row.available.get_val() && members.by_id.contains_key(&row.id);
        let current = self.tab_stop.get();
        let next = members
            .order
            .iter()
            .filter(available)
            .find(|r| Some(r.id) == current)
            .or_else(|| members.order.iter().find(available))
            .map(|r| r.id);
        Self::publish_tab_stop(members, self.tab_stop.replace(next), next);
    }

    fn publish_tab_stop(members: &Members, previous: Option<ElementId>, next: Option<ElementId>) {
        if previous != next
            && let Some(member) = previous.and_then(|id| members.by_id.get(&id))
        {
            member.interaction.set_tab_stop(false);
        }
        if let Some(member) = next.and_then(|id| members.by_id.get(&id)) {
            member.interaction.set_tab_stop(true);
        }
    }

    pub(super) fn open_changed(&self, menu: &Rc<Model>, open: bool) -> anyhow::Result<()> {
        if open {
            let previous = self
                .active
                .replace(Some(menu.context()))
                .and_then(|value| value.model());
            // A sibling handoff keeps the bar open while the previous menu closes.
            self.submenu_open.set_if_changed(true);
            if let Some(previous) = previous
                && !Rc::ptr_eq(&previous, menu)
                && previous.dialog.is_open()
            {
                previous.dialog.request_change(
                    false,
                    DialogChangeReason::SiblingOpen,
                    None,
                    None,
                )?;
            }
        } else {
            let active = self
                .active
                .borrow()
                .as_ref()
                .and_then(DropdownMenuContext::model);
            if active.is_some_and(|active| Rc::ptr_eq(&active, menu)) {
                self.active.borrow_mut().take();
            }
            let still_open = self.current_menu().is_some();
            if !still_open {
                self.press.clear();
            }
            self.submenu_open.set_if_changed(still_open);
        }
        Ok(())
    }

    fn current_menu(&self) -> Option<Rc<Model>> {
        if let Some(menu) = self
            .active
            .borrow()
            .as_ref()
            .and_then(DropdownMenuContext::model)
            && menu.dialog.is_open()
        {
            return Some(menu);
        }
        self.members
            .borrow()
            .order
            .iter()
            .filter_map(|row| row.menu.model())
            .find(|menu| menu.dialog.is_open())
    }

    fn member(&self, id: ElementId) -> Option<Rc<Member>> {
        self.members
            .borrow()
            .by_id
            .get(&id)
            .filter(|row| row.available.get_val())
            .cloned()
    }

    pub fn is_tab_stop(&self, id: ElementId) -> bool {
        self.tab_stop.get() == Some(id)
    }

    pub fn focus_trigger(&self, id: ElementId, open_from_focus: bool) -> anyhow::Result<()> {
        let Some(member) = self.member(id) else {
            return Ok(());
        };
        Self::publish_tab_stop(
            &self.members.borrow(),
            self.tab_stop.replace(Some(id)),
            Some(id),
        );
        if open_from_focus
            && self.current_menu().is_some()
            && let Some(menu) = member.menu.model()
        {
            let active = menu.dialog.state()?.trigger.get_val();
            if !menu.dialog.is_open()
                || active != Some(id)
                || menu.dialog.change_reason() == DialogChangeReason::TriggerHover
            {
                menu.request_entry(
                    id,
                    EntryFocus::Popup,
                    DialogChangeReason::TriggerFocus,
                    None,
                )?;
            }
        }
        Ok(())
    }

    pub fn hover_trigger(&self, id: ElementId) -> anyhow::Result<bool> {
        let Some(member) = self.member(id) else {
            return Ok(false);
        };
        if self.current_menu().is_none() {
            return Ok(false);
        }
        if let Some(menu) = member.menu.model()
            && (!menu.dialog.is_open() || menu.dialog.state()?.trigger.get_val() != Some(id))
        {
            return menu.request_entry(
                id,
                EntryFocus::Popup,
                DialogChangeReason::TriggerHover,
                None,
            );
        }
        Ok(false)
    }

    pub fn press_trigger(&self, id: ElementId, source: ActivationSource) -> anyhow::Result<()> {
        self.press.clear();
        let started = Instant::now();
        if let Some(member) = self.member(id)
            && member.menu.activate_bar_trigger(id, source, None)?
            && member.menu.is_open()
        {
            self.press.start(id, started);
        }
        Ok(())
    }

    pub fn keyboard_target(
        &self,
        ctx: &BuildContext,
        current: ElementId,
        key: &Key,
        from_popup: bool,
    ) -> anyhow::Result<Option<ElementId>> {
        self.refresh(ctx)?;
        let orientation = self.orientation.get_val();
        if self.disabled.get_val() || (from_popup && orientation == Orientation::Vertical) {
            return Ok(None);
        }
        let (next, prev) = match (orientation, self.direction.get_val()) {
            (Orientation::Vertical, _) => (NamedKey::ArrowDown, NamedKey::ArrowUp),
            (_, Direction::Ltr) => (NamedKey::ArrowRight, NamedKey::ArrowLeft),
            (_, Direction::Rtl) => (NamedKey::ArrowLeft, NamedKey::ArrowRight),
        };
        let members = self.members.borrow();
        let available: Vec<_> = members
            .order
            .iter()
            .filter(|row| {
                row.available.get_val() && ctx.tree.node(row.id).is_ok_and(|n| n.is_visible())
            })
            .collect();
        let from = available.iter().position(|row| row.id == current);
        let index = match key {
            Key::Named(NamedKey::Home) if !from_popup && !available.is_empty() => Some(0),
            Key::Named(NamedKey::End) if !from_popup => available.len().checked_sub(1),
            Key::Named(key) if *key == next || *key == prev => {
                step(available.len(), from, *key == next, self.loop_focus.get())
            }
            _ => None,
        };
        Ok(index
            .map(|index| available[index].id)
            .filter(|id| *id != current))
    }
}

pub(crate) fn open_direction(
    orientation: Orientation,
    direction: Direction,
    key: &Key,
) -> Option<bool> {
    match (orientation, direction, key) {
        (Orientation::Horizontal, _, Key::Named(NamedKey::ArrowDown))
        | (Orientation::Vertical, Direction::Ltr, Key::Named(NamedKey::ArrowRight))
        | (Orientation::Vertical, Direction::Rtl, Key::Named(NamedKey::ArrowLeft)) => Some(true),
        (Orientation::Horizontal, _, Key::Named(NamedKey::ArrowUp)) => Some(false),
        _ => None,
    }
}
