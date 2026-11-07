//! The model only indexes parts that belong to the command's committed native subtree.
use super::{
    CommandEvents, CommandFilter, CommandProps, CommandSelectHandler, CommandState,
    collection::{Collection, Stamp},
    score,
};
use crate::{bindings::Bindings, owner::Owner, scroll_area::ScrollAreaContext};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTree,
    semantics::{SemanticChildren, SemanticNodeRef, SemanticTarget, SemanticTargets},
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(super) struct Item {
    pub value: String,
    pub keywords: Vec<String>,
    pub disabled: StateCell<bool>,
    pub force_mount: Option<StateCell<bool>>,
    pub on_select: Option<CommandSelectHandler>,
}
pub(super) enum Kind {
    Input,
    List {
        sizer: ElementId,
        scroll: ScrollAreaContext,
    },
    Group {
        heading: Option<ElementId>,
        force_mount: StateCell<bool>,
    },
    Item(Item),
    Empty,
    Separator(StateCell<bool>),
    Shortcut,
}
pub(super) struct Part {
    pub id: ElementId,
    pub kind: Kind,
    pub semantics: SemanticNodeRef,
    pub visible: StateCell<bool>,
    pub order: StateCell<i32>,
    pub selected: StateCell<bool>,
    pub has_shortcut: StateCell<bool>,
}
impl Part {
    pub fn item(&self) -> Option<&Item> {
        match &self.kind {
            Kind::Item(item) => Some(item),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub(super) struct Config {
    pub state: CommandState,
    pub controlled: bool,
    pub filter: Option<CommandFilter>,
    pub events: CommandEvents,
}
pub(super) struct Inner {
    pub id: ElementId,
    owner: Owner,
    alive: Cell<bool>,
    config: RefCell<Option<Config>>,
    pub revision: Cell<u64>,
    pub parts: RefCell<HashMap<ElementId, Rc<Part>>>,
    pub collection: RefCell<Collection>,
    pub prepared: Cell<Option<Stamp>>,
    preparing: Cell<bool>,
    pub(super) initializing: Cell<bool>,
    pub(super) value: State<Option<String>>,
    active: StateCell<Option<ElementId>>,
    pub(super) list: StateCell<Option<ElementId>>,
    pub(super) input: Cell<Option<ElementId>>,
    scroll_pending: Cell<bool>,
    pub(super) in_dialog: StateCell<bool>,
    pub(super) dialog_focus: RefCell<Option<Rc<super::dialog::AutoFocus>>>,
    pub(super) label: State<String>,
    redraw: Box<dyn Fn()>,
}

#[derive(Clone)]
pub(super) struct Model(pub Rc<Inner>);

/// Lifetime-checked connections to a single command root.
#[derive(Clone)]
pub struct CommandContext(Weak<Inner>);
impl CommandContext {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        Ok(Model(
            self.0
                .upgrade()
                .filter(|inner| inner.alive.get())
                .ok_or_else(|| anyhow::anyhow!("Command has retired"))?,
        ))
    }
    /// The highlighted value in the committed command collection.
    pub fn value(&self) -> anyhow::Result<Option<String>> {
        Ok(self.model()?.0.value.get_ref().clone())
    }
    pub fn state(&self) -> anyhow::Result<CommandState> {
        Ok(self.model()?.config()?.state)
    }
}

struct RootLease(Model);
impl Drop for RootLease {
    fn drop(&mut self) {
        let m = &self.0.0;
        m.alive.set(false);
        m.parts.borrow_mut().clear();
        m.config.take();
        m.collection.take();
    }
}
impl Model {
    pub fn new(ctx: &mut BuildContext, widget: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let owner = Owner::new(ctx, widget, "Command")?;
        let redraw = widget.get_base().get_redraw_signal();
        let model = Self(Rc::new(Inner {
            id: widget.id(),
            owner,
            alive: Cell::new(true),
            config: RefCell::default(),
            revision: Cell::default(),
            parts: RefCell::default(),
            collection: RefCell::default(),
            prepared: Cell::default(),
            preparing: Cell::default(),
            initializing: Cell::default(),
            value: State::default(),
            active: StateCell::default(),
            list: StateCell::default(),
            input: Cell::default(),
            scroll_pending: Cell::default(),
            in_dialog: StateCell::default(),
            dialog_focus: RefCell::default(),
            label: State::default(),
            redraw: Box::new(move || redraw.set(true)),
        }));
        let lease = RootLease(model.clone());
        ctx.on_unmount(widget.id(), move |_| {
            drop(lease);
            Ok(())
        })?;

        Ok(model)
    }
    pub fn context(&self) -> CommandContext {
        CommandContext(Rc::downgrade(&self.0))
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.0.owner.validate(ctx)
    }
    pub fn config(&self) -> anyhow::Result<Config> {
        self.0
            .config
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Configure Command before its parts"))
    }
    pub fn configure(
        &self,
        state: &CommandState,
        props: CommandProps<'_>,
        events: CommandEvents,
        bindings: &Bindings,
    ) {
        self.0.config.replace(Some(Config {
            state: state.clone(),
            controlled: props.controlled,
            filter: props.filter,
            events,
        }));
        self.0.label.set_if_changed(props.label.to_owned());
        self.0.prepared.set(None);
        let initial = normalized(&state.value);
        self.0.initializing.set(initial.is_none());
        self.publish_value(initial);
        self.0.scroll_pending.set(true);
        let redraw = self.context();
        let wake = move || {
            if let Ok(m) = redraw.model() {
                (m.0.redraw)();
            }
        };
        let watch = state.search.watch(wake.clone());
        bindings.on_retire(move || drop(watch));
        let watch = state.value.watch(wake.clone());
        bindings.on_retire(move || drop(watch));
        bindings.watch(&state.should_filter, move |_| wake());
        self.invalidate();
    }
    pub fn register(
        &self,
        ctx: &BuildContext,
        widget: &mut impl Widget,
        kind: Kind,
        bindings: &Bindings,
    ) -> anyhow::Result<Rc<Part>> {
        self.validate(ctx)?;
        self.config()?;
        let id = widget.id();
        let part = Rc::new(Part {
            id,
            kind,
            semantics: widget.semantic_node_ref(),
            visible: StateCell::new(true),
            order: StateCell::new(0),
            selected: StateCell::new(false),
            has_shortcut: StateCell::new(false),
        });
        let context = self.context();
        let invalidate = move |_| {
            if let Ok(model) = context.model() {
                model.invalidate();
            }
        };
        match &part.kind {
            Kind::Item(item) => {
                bindings.watch(&item.disabled, invalidate.clone());
                if let Some(force) = &item.force_mount {
                    bindings.watch(force, invalidate);
                }
            }
            Kind::Group { force_mount, .. } | Kind::Separator(force_mount) => {
                bindings.watch(force_mount, invalidate);
            }
            _ => {}
        }
        self.0.parts.borrow_mut().insert(id, part.clone());
        let context = self.context();
        let registration = Rc::downgrade(&part);
        bindings.on_retire(move || {
            let Ok(model) = context.model() else { return };
            let mut parts = model.0.parts.borrow_mut();
            if parts
                .get(&id)
                .is_some_and(|p| registration.ptr_eq(&Rc::downgrade(p)))
            {
                parts.remove(&id);
                drop(parts);
                model.invalidate();
            }
        });
        self.invalidate();
        Ok(part)
    }
    pub(super) fn invalidate(&self) {
        self.0.revision.set(self.0.revision.get().wrapping_add(1));
        (self.0.redraw)();
    }
    pub(super) fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        if self.0.config.borrow().is_none() || self.0.preparing.replace(true) {
            return Ok(());
        }
        let result = self.reconcile(ctx);
        self.0.preparing.set(false);
        result
    }
    pub(super) fn publish_value(&self, next: Option<String>) {
        let previous = self.0.value.get_ref().clone();
        let collection = self.0.collection.borrow();
        let previous_rows = previous.as_ref().and_then(|v| collection.values.get(v));
        let rows = next.as_ref().and_then(|v| collection.values.get(v));
        let set = |row: &Part, selected| {
            row.selected.set_if_changed(selected);
            for shortcut in collection.shortcuts.get(&row.id).into_iter().flatten() {
                shortcut.selected.set_if_changed(selected);
            }
        };
        if previous != next
            && let Some(rows) = previous_rows
        {
            for row in rows {
                set(row, false);
            }
        }
        let active = rows.and_then(|rows| rows.first()).map(|row| row.id);
        if let Some(rows) = rows {
            for row in rows {
                set(row, true);
            }
        }
        drop(collection);
        self.0.active.set_if_changed(active);
        self.0.value.set_if_changed(next);
    }
    pub(super) fn request_value(&self, next: Option<String>, reveal: bool) -> anyhow::Result<()> {
        // cmdk treats a trimmed empty value as absent. Publishing it as a live value
        // would fight normalization of the uncontrolled source on the next prepare.
        let next = next.filter(|value| !value.is_empty());
        if *self.0.value.get_ref() == next {
            return Ok(());
        }
        let c = self.config()?;
        if reveal {
            self.0.scroll_pending.set(true);
        }
        self.publish_value(next.clone());
        if c.controlled {
            if let Some(change) = &c.events.on_value_change {
                change(next.as_deref())?;
            }
        } else {
            c.state.value.set_if_changed(next);
        }
        (self.0.redraw)();
        Ok(())
    }
    pub(super) fn pointer(&self, id: ElementId, execute: bool) -> anyhow::Result<bool> {
        if !execute && self.config()?.state.disable_pointer_selection.get_val() {
            return Ok(false);
        }
        let part = {
            let collection = self.0.collection.borrow();
            collection
                .positions
                .get(&id)
                .map(|index| collection.visible_items[*index].clone())
        };
        let Some(part) = part else { return Ok(false) };
        if part.item().is_some_and(|item| !item.disabled.get_val()) {
            self.0.initializing.set(false);
        }
        self.select_item(&part, execute)?;
        Ok(true)
    }
    pub(super) fn select_item(&self, part: &Part, execute: bool) -> anyhow::Result<()> {
        let Some(item) = part.item().filter(|item| !item.disabled.get_val()) else {
            return Ok(());
        };
        if self.0.value.get_ref().as_deref() != Some(item.value.as_str()) {
            self.request_value(Some(item.value.clone()), false)?;
        }
        if execute && let Some(select) = &item.on_select {
            select(&item.value)?;
        }
        Ok(())
    }
    pub(super) fn active_id(&self) -> Option<ElementId> {
        self.0.active.get_val()
    }
    pub fn active_descendant(&self) -> SemanticTarget {
        let context = self.context();
        SemanticTarget::computed(move || context.model().ok()?.active_id())
    }
    pub fn controls(&self) -> SemanticTargets {
        let context = self.context();
        SemanticTargets::computed(move || {
            context
                .model()
                .ok()
                .and_then(|m| m.0.list.get_val())
                .into_iter()
                .collect()
        })
    }
    pub fn children(&self, scope: ElementId) -> SemanticChildren {
        let context = self.context();
        SemanticChildren::computed(move || {
            let Ok(m) = context.model() else {
                return Vec::new();
            };
            let c = m.0.collection.borrow();
            c.ordered
                .get(&scope)
                .into_iter()
                .flatten()
                .filter(|p| p.visible.get_val())
                .map(|p| p.semantics.clone())
                .collect()
        })
    }
    pub(super) fn reveal(&self, tree: &LayoutTree) -> anyhow::Result<()> {
        if !self.0.scroll_pending.get() {
            return Ok(());
        }
        let (list, heading) = {
            let c = self.0.collection.borrow();
            let heading = self.active_id().and_then(|id| c.first_item_heading(id));
            (c.list.clone(), heading)
        };
        let (Some(list), Some(active)) = (list, self.active_id()) else {
            return Ok(());
        };
        let Kind::List { sizer, scroll } = &list.kind else {
            unreachable!()
        };
        let snapshot = scroll.snapshot()?;
        if snapshot.viewport.1 <= 0. {
            return Ok(());
        }
        let bounds = |id: ElementId| -> anyhow::Result<Option<(f32, f32)>> {
            let node = tree.node(id)?;
            let h = node.layout().size.height;
            let y = node
                .ancestors()
                .take_while(|n| n.id() != *sizer)
                .map(|n| n.layout().location.y)
                .sum::<f32>();
            Ok((h > 0.).then_some((y, y + h)))
        };
        let Some((start, end)) = bounds(active)? else {
            return Ok(());
        };
        let view_height = snapshot.viewport.1;
        let mut offset = snapshot.offset.1;
        let mut nearest = |start: f32, end: f32| {
            if start < offset + 4. {
                offset = start - 4.;
            } else if end > offset + view_height - 4. {
                offset = end + 4. - view_height;
            }
        };
        if let Some(id) = heading
            && let Some((start, end)) = bounds(id)?
        {
            nearest(start, end);
        }
        nearest(start, end);
        self.0.scroll_pending.set(false);
        scroll.scroll_to(snapshot.offset.0, offset)?;
        Ok(())
    }
}

pub(super) fn normalized(source: &State<Option<String>>) -> Option<String> {
    source
        .get_ref()
        .as_deref()
        .map(score::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
