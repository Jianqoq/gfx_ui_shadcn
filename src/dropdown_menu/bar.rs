//! Window-owned navigation and opening policy shared by menubar triggers and menu popups.
use super::{
    DropdownMenuContext,
    model::{EntryFocus, Model, step},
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
    interaction::component_event::MouseUp,
    scene::event_ctx::EventCtx,
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    time::{Duration, Instant},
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
}
impl Bar {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        direction: StateCell<Direction>,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        Ok(Rc::new(Self {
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
        }))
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

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.refresh(ctx)?;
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
            self.submenu_open
                .set_if_changed(self.current_menu().is_some());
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

    pub fn finish_press(
        &self,
        event: &mut EventCtx<MouseUp>,
        trigger_bounds: Option<super::AnchorRect>,
        started: Instant,
    ) -> anyhow::Result<()> {
        let Some(menu) = self.current_menu() else {
            return Ok(());
        };
        let pointer = event.pointer();
        if menu
            .popup
            .get()
            .is_some_and(|popup| pointer.is_within(popup))
        {
            if started.elapsed() >= Duration::from_millis(200)
                && let Some(row) = menu.release_row(pointer)
            {
                // Use the live row's real activation path, including its callback and close policy.
                event.request_activation(row);
            }
            return Ok(());
        }
        let near_trigger = trigger_bounds.is_some_and(|rect| {
            let (x, y) = (f64::from(event.event.x), f64::from(event.event.y));
            x >= rect.x - 2.0
                && x <= rect.x + rect.width + 2.0
                && y >= rect.y - 2.0
                && y <= rect.y + rect.height + 2.0
        });
        if !near_trigger && !pointer.is_within(self.id) {
            batch(|| {
                menu.dialog
                    .request_change(false, DialogChangeReason::CancelOpen, None, None)
            })?;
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
