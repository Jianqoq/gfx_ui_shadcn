use super::{DropdownMenuState, DropdownMenuStatus, bar::MenubarContext};
use crate::{
    bindings::Bindings,
    dialog::{DialogChangeReason, DialogContext},
    direction::Direction,
    typeahead::Typeahead,
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    input::{ElementState, Key, KeyInput, ModifiersState, NamedKey},
    interaction::{WindowPointer, component_event::ActivationSource},
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    time::Instant,
};

#[derive(Clone, Copy)]
pub(super) struct Behavior {
    pub loop_focus: bool,
    pub highlight_on_hover: bool,
}
impl Default for Behavior {
    fn default() -> Self {
        Self {
            loop_focus: true,
            highlight_on_hover: true,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EntryFocus {
    Popup,
    First,
    Last,
}
pub(super) struct Row {
    pub id: ElementId,
    pub label: String,
    pub disabled: StateCell<bool>,
    pub child: Option<DropdownMenuContext>,
}
#[derive(Default)]
struct Collection {
    entries: HashMap<ElementId, Rc<Row>>,
    order: Vec<Rc<Row>>,
    tree_generation: Option<u64>,
}
impl Collection {
    fn refresh(&mut self, ctx: &BuildContext, popup: ElementId) -> anyhow::Result<()> {
        let generation = ctx.tree.structure_generation();
        if self.tree_generation == Some(generation) {
            return Ok(());
        }
        self.order.clear();
        if ctx.tree.has_node(popup) {
            // Layout topology follows authored child order, including wrappers and dynamic groups.
            // Geometry, hover and focus changes never rebuild this collection.
            let mut pending: Vec<_> = ctx.tree.node(popup)?.child_ids().collect();
            pending.reverse();
            while let Some(id) = pending.pop() {
                if let Some(row) = self.entries.get(&id) {
                    self.order.push(row.clone());
                    continue;
                }
                let start = pending.len();
                pending.extend(ctx.tree.node(id)?.child_ids());
                pending[start..].reverse();
            }
        }
        self.tree_generation = Some(generation);
        Ok(())
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum MenuRecipe {
    #[default]
    Dropdown,
    Context,
    Menubar,
}
impl MenuRecipe {
    pub(super) fn slot(self, part: &str) -> String {
        let prefix = match self {
            Self::Dropdown => "dropdown-menu",
            Self::Context => "context-menu",
            Self::Menubar => "menubar",
        };
        format!("{prefix}-{part}")
    }
}
pub(super) struct Model {
    pub dialog: DialogContext,
    pub direction: StateCell<Direction>,
    pub behavior: Cell<Behavior>,
    pub recipe: Cell<MenuRecipe>,
    pub bar: RefCell<Option<MenubarContext>>,
    pub disabled: StateCell<bool>,
    pub parent: RefCell<Option<DropdownMenuContext>>,
    active_child: RefCell<Option<DropdownMenuContext>>,
    pub entry: Cell<Option<EntryFocus>>,
    pub popup: Cell<Option<ElementId>>,
    rows: RefCell<Collection>,
    typeahead: RefCell<Typeahead>,
}
/// Handle to a single window-owned menu. It does not keep a removed menu alive.
#[derive(Clone)]
pub struct DropdownMenuContext(Weak<Model>);
impl DropdownMenuContext {
    pub(super) fn model(&self) -> Option<Rc<Model>> {
        self.0.upgrade()
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Rc<Model>> {
        let model = self
            .model()
            .ok_or_else(|| anyhow::anyhow!("Dropdown menu has retired"))?;
        model.dialog.validate_window(ctx)?;
        Ok(model)
    }
    pub(crate) fn validate_context_trigger(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let model = self.validate(ctx)?;
        anyhow::ensure!(
            model.dialog.is_context_menu_root(),
            "ContextMenuTrigger requires a configured ContextMenu root"
        );
        Ok(())
    }
    pub(crate) fn context_trigger_enabled(&self) -> bool {
        self.model()
            .is_some_and(|model| model.context_trigger_enabled())
    }
    pub(crate) fn invoke_context_at(
        &self,
        anchor: super::AnchorRect,
        trigger: ElementId,
        source: ActivationSource,
    ) -> anyhow::Result<bool> {
        let Some(model) = self.model().filter(|model| model.context_trigger_enabled()) else {
            return Ok(false);
        };
        model.dialog.set_context_menu_anchor(anchor)?;
        let accepted = model.dialog.request_change(
            true,
            DialogChangeReason::TriggerPress,
            Some(trigger),
            Some(source),
        )?;
        // An outside press and its matching release can reanchor a retained popup. The
        // exiting child must not return focus to its old row instead of the new popup.
        if accepted && model.dialog.is_open() {
            model.entry.set(Some(EntryFocus::Popup));
        }
        Ok(accepted)
    }
    pub(crate) fn menubar_trigger(
        &self,
        ctx: &BuildContext,
    ) -> anyhow::Result<(MenubarContext, DialogContext, StateCell<bool>)> {
        let model = self.validate(ctx)?;
        anyhow::ensure!(
            model.parent.borrow().is_none(),
            "A menubar trigger requires a top-level menu"
        );
        let bar = model
            .bar
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Configure MenubarMenu before its trigger"))?;
        bar.validate(ctx)?;
        Ok((bar, model.dialog.clone(), model.disabled.clone()))
    }
    pub(crate) fn activate_bar_trigger(
        &self,
        id: ElementId,
        source: ActivationSource,
        direction: Option<bool>,
    ) -> anyhow::Result<bool> {
        let Some(model) = self.model() else {
            return Ok(false);
        };
        if let Some(first) = direction {
            return model.open_at(
                id,
                if first {
                    EntryFocus::First
                } else {
                    EntryFocus::Last
                },
            );
        }
        if model.dialog.is_open() && model.dialog.state()?.trigger.get_val() == Some(id) {
            return gfx_ui::var::batch(|| {
                model.dialog.request_change(
                    false,
                    DialogChangeReason::TriggerPress,
                    Some(id),
                    Some(source),
                )
            });
        }
        model.request_entry(
            id,
            if source == ActivationSource::Keyboard {
                EntryFocus::First
            } else {
                EntryFocus::Popup
            },
            DialogChangeReason::TriggerPress,
            Some(source),
        )
    }
    pub fn state(&self) -> anyhow::Result<DropdownMenuState> {
        self.model()
            .ok_or_else(|| anyhow::anyhow!("Dropdown menu has retired"))?
            .dialog
            .state()
    }
    pub fn is_open(&self) -> bool {
        self.model().is_some_and(|m| m.dialog.is_open())
    }
    pub fn popup_id(&self) -> Option<ElementId> {
        self.model()?.dialog.popup_id()
    }
    pub fn status(&self) -> DropdownMenuStatus {
        self.model()
            .map_or(DropdownMenuStatus::Closed, |m| m.dialog.status())
    }
    pub fn open(&self, trigger: Option<ElementId>) -> anyhow::Result<bool> {
        self.model()
            .ok_or_else(|| anyhow::anyhow!("Dropdown menu has retired"))?
            .dialog
            .open(trigger)
    }
    pub fn close(&self) -> anyhow::Result<bool> {
        self.model()
            .ok_or_else(|| anyhow::anyhow!("Dropdown menu has retired"))?
            .dialog
            .close()
    }
}
impl Model {
    pub fn new(dialog: DialogContext, direction: StateCell<Direction>) -> Rc<Self> {
        Rc::new(Self {
            dialog,
            direction,
            behavior: Cell::new(Behavior::default()),
            recipe: Cell::new(MenuRecipe::Dropdown),
            bar: RefCell::default(),
            disabled: StateCell::new(false),
            parent: RefCell::default(),
            active_child: RefCell::default(),
            entry: Cell::new(None),
            popup: Cell::new(None),
            rows: RefCell::default(),
            typeahead: RefCell::default(),
        })
    }
    fn context_trigger_enabled(&self) -> bool {
        !self.disabled.get_val() && self.dialog.is_context_menu_root()
    }
    pub fn context(self: &Rc<Self>) -> DropdownMenuContext {
        DropdownMenuContext(Rc::downgrade(self))
    }
    pub fn register(self: &Rc<Self>, row: Row, bindings: &Bindings) {
        let id = row.id;
        let row = Rc::new(row);
        let mut rows = self.rows.borrow_mut();
        rows.entries.insert(id, row.clone());
        rows.tree_generation = None;
        drop(rows);
        let menu = self.context();
        bindings.on_retire(move || {
            if let Some(model) = menu.model() {
                let mut rows = model.rows.borrow_mut();
                if rows
                    .entries
                    .get(&id)
                    .is_some_and(|current| Rc::ptr_eq(current, &row))
                {
                    rows.entries.remove(&id);
                    rows.tree_generation = None;
                }
            }
        });
    }
    pub fn bind_popup(self: &Rc<Self>, id: ElementId, bindings: &Bindings) {
        self.popup.set(Some(id));
        self.rows.borrow_mut().tree_generation = None;
        let menu = self.context();
        bindings.on_retire(move || {
            if let Some(model) = menu.model()
                && model.popup.get() == Some(id)
            {
                model.popup.set(None);
                let mut rows = model.rows.borrow_mut();
                rows.order.clear();
                rows.tree_generation = None;
            }
        });
    }
    fn refresh(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        if let Some(popup) = self.popup.get() {
            self.rows.borrow_mut().refresh(ctx, popup)?;
        }
        Ok(())
    }
    pub fn focus_edge(
        &self,
        ctx: &BuildContext,
        edge: EntryFocus,
    ) -> anyhow::Result<Option<ElementId>> {
        if edge == EntryFocus::Popup {
            return Ok(self.popup.get());
        }
        self.refresh(ctx)?;
        let rows = self.rows.borrow();
        Ok(match edge {
            EntryFocus::First => rows.order.first(),
            EntryFocus::Last => rows.order.last(),
            EntryFocus::Popup => unreachable!(),
        }
        .map(|row| row.id))
    }
    pub fn open_at(&self, trigger: ElementId, edge: EntryFocus) -> anyhow::Result<bool> {
        if self.dialog.is_open() {
            self.entry.set(Some(edge));
            return Ok(true);
        }
        self.request_entry(
            trigger,
            edge,
            DialogChangeReason::ListNavigation,
            Some(ActivationSource::Keyboard),
        )
    }
    pub fn request_entry(
        &self,
        trigger: ElementId,
        edge: EntryFocus,
        reason: DialogChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        let accepted = self
            .dialog
            .request_change(true, reason, Some(trigger), source)?;
        if accepted {
            self.entry.set(Some(edge));
        }
        Ok(accepted)
    }
    pub fn active_child(&self) -> Option<Rc<Self>> {
        self.active_child
            .borrow()
            .as_ref()
            .and_then(DropdownMenuContext::model)
            .filter(|child| child.dialog.is_open())
    }
    pub fn child_open_changed(&self, child: &Rc<Self>, open: bool) -> anyhow::Result<()> {
        if !open {
            let mut active = self.active_child.borrow_mut();
            if active
                .as_ref()
                .is_some_and(|active| active.0.ptr_eq(&Rc::downgrade(child)))
            {
                active.take();
            }
            return Ok(());
        }
        let previous = self.active_child.replace(Some(child.context()));
        if let Some(previous) = previous.and_then(|previous| previous.model())
            && !Rc::ptr_eq(&previous, child)
            && previous.dialog.is_open()
        {
            previous
                .dialog
                .request_change(false, DialogChangeReason::SiblingOpen, None, None)?;
        }
        Ok(())
    }
    pub fn close_hierarchy(self: &Rc<Self>, source: ActivationSource) -> anyhow::Result<()> {
        let mut root = self.clone();
        loop {
            let parent = root
                .parent
                .borrow()
                .as_ref()
                .and_then(DropdownMenuContext::model);
            let Some(parent) = parent else { break };
            root = parent;
        }
        if root.recipe.get() == MenuRecipe::Menubar {
            gfx_ui::var::batch(|| {
                root.dialog
                    .request_change(false, DialogChangeReason::ItemPress, None, Some(source))
            })?;
        } else {
            root.dialog
                .request_change(false, DialogChangeReason::ItemPress, None, Some(source))?;
        }
        Ok(())
    }
    pub fn release_row(&self, pointer: WindowPointer<'_>) -> Option<ElementId> {
        if !self.dialog.is_open() || self.disabled.get_val() {
            return None;
        }
        if let Some(child) = self.active_child()
            && let Some(row) = child.release_row(pointer)
        {
            return Some(row);
        }
        self.rows
            .borrow()
            .entries
            .values()
            // The pinned Menu treats checkboxes and radios as ordinary release
            // targets. Only submenu triggers have their own opening gesture.
            .find(|row| row.child.is_none() && !row.disabled.get_val() && pointer.is_within(row.id))
            .map(|row| row.id)
    }
    pub fn is_row(&self, id: ElementId) -> bool {
        self.rows.borrow().entries.contains_key(&id)
    }
    pub fn reset_session(&self) {
        self.entry.set(None);
        *self.typeahead.borrow_mut() = Typeahead::default();
    }
    pub fn keyboard(
        &self,
        e: &mut EventCtx<KeyInput>,
        modifiers: ModifiersState,
        active: Option<ElementId>,
    ) -> anyhow::Result<()> {
        if e.event.state != ElementState::Pressed
            || !self.dialog.is_open()
            || self.disabled.get_val()
        {
            return Ok(());
        }
        let key = e.event.logical_key.clone();
        let (enter, leave) = match self.direction.get_val() {
            Direction::Ltr => (NamedKey::ArrowRight, NamedKey::ArrowLeft),
            Direction::Rtl => (NamedKey::ArrowLeft, NamedKey::ArrowRight),
        };
        if key == Key::Named(leave) && self.parent.borrow().is_some() {
            self.dialog.request_change(
                false,
                DialogChangeReason::ListNavigation,
                None,
                Some(ActivationSource::Keyboard),
            )?;
            return Ok(());
        }
        self.refresh(&e.build_context()?)?;
        let rows = self.rows.borrow();
        let index = active.and_then(|id| rows.order.iter().position(|row| row.id == id));
        if key == Key::Named(enter) {
            let child = index.and_then(|i| {
                let row = &rows.order[i];
                if row.disabled.get_val() {
                    return None;
                }
                Some((row.id, row.child.as_ref()?.clone()))
            });
            drop(rows);
            if let Some((id, child)) = child
                && let Some(child) = child.model()
            {
                child.open_at(id, EntryFocus::First)?;
                return Ok(());
            }
            return self.relay_bar_key(e, &key);
        }
        let target = match key {
            Key::Named(NamedKey::Home) => (!rows.order.is_empty()).then_some(0),
            Key::Named(NamedKey::End) => rows.order.len().checked_sub(1),
            Key::Named(NamedKey::ArrowUp) => step(
                rows.order.len(),
                index,
                false,
                self.behavior.get().loop_focus,
            ),
            Key::Named(NamedKey::ArrowDown) => step(
                rows.order.len(),
                index,
                true,
                self.behavior.get().loop_focus,
            ),
            Key::Character(ref text)
                if !modifiers.control_key() && !modifiers.super_key() && !modifiers.alt_key() =>
            {
                let mut chars = text.chars();
                let Some(c) = chars
                    .next()
                    .filter(|c| !c.is_control() && !c.is_whitespace())
                else {
                    return Ok(());
                };
                if chars.next().is_some() {
                    return Ok(());
                }
                // Unlike Select, disabled Menu rows participate in list navigation and typeahead.
                let labels: Vec<_> = rows
                    .order
                    .iter()
                    .map(|row| (row.label.clone(), false))
                    .collect();
                self.typeahead
                    .borrow_mut()
                    .find(&labels, c, index, Instant::now())
            }
            _ => None,
        }
        .map(|index| rows.order[index].id);
        drop(rows);
        if let Some(id) = target {
            e.request_focus(id);
        } else if key == Key::Named(leave) {
            self.relay_bar_key(e, &key)?;
        }
        Ok(())
    }

    fn relay_bar_key(&self, event: &mut EventCtx<KeyInput>, key: &Key) -> anyhow::Result<()> {
        if self.parent.borrow().is_none()
            && let Some(bar) = self.bar.borrow().as_ref().and_then(MenubarContext::model)
            && let Some(trigger) = self.dialog.state()?.trigger.get_val()
            && let Some(next) = bar.keyboard_target(&event.build_context()?, trigger, key, true)?
        {
            event.request_focus(next);
        }
        Ok(())
    }
}

pub(super) fn step(len: usize, from: Option<usize>, forward: bool, wrap: bool) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match (from, forward) {
        (None, true) => Some(0),
        (None, false) => Some(last),
        (Some(i), true) if i < last => Some(i + 1),
        (Some(i), false) if i > 0 => Some(i - 1),
        (Some(_), true) if wrap => Some(0),
        (Some(_), false) if wrap => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_has_explicit_empty_single_and_non_looping_edges() {
        assert_eq!(step(0, None, true, true), None);
        assert_eq!(step(3, None, true, false), Some(0));
        assert_eq!(step(3, None, false, false), Some(2));
        assert_eq!(step(3, Some(0), false, true), Some(2));
        assert_eq!(step(3, Some(0), false, false), None);
        assert_eq!(step(3, Some(2), true, true), Some(0));
        assert_eq!(step(3, Some(2), true, false), None);
        assert_eq!(step(1, Some(0), true, true), Some(0));
    }
}
