//! Committed value, window-local registration and keyboard order.
mod focus;
mod hover;
mod mount;
use super::{
    AnchorRect, NavigationMenuActivationDirection as ActivationDirection,
    NavigationMenuChangeEvent, NavigationMenuChangeReason as Reason, NavigationMenuEvents,
    NavigationMenuProps, NavigationMenuState, Orientation, Placement, hierarchy::Hierarchy,
};
use crate::{
    bindings::Bindings, direction::DirectionReading, owner::Owner,
    popup_retirement::PopupRetirements,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    interaction::component_event::ActivationSource,
    var::{State, StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    time::Duration,
};

#[derive(Clone)]
pub struct NavigationMenuContext<T: Clone + PartialEq + 'static = usize>(Weak<Model<T>>);

impl<T: Clone + PartialEq + 'static> NavigationMenuContext<T> {
    pub(super) fn model(&self) -> anyhow::Result<Rc<Model<T>>> {
        self.0
            .upgrade()
            .filter(|model| model.alive.get())
            .ok_or_else(|| anyhow::anyhow!("NavigationMenu has retired"))
    }

    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Rc<Model<T>>> {
        let model = self.model()?;
        model.owner.validate(ctx)?;
        Ok(model)
    }

    pub fn value(&self) -> anyhow::Result<State<Option<T>>> {
        Ok(self.model()?.config()?.state.value)
    }

    pub fn select(&self, value: Option<T>) -> anyhow::Result<bool> {
        self.model()?
            .request(value, Reason::Programmatic, None, None)
    }

    pub fn activation_direction(&self) -> anyhow::Result<StateCell<ActivationDirection>> {
        Ok(self.model()?.activation_direction.clone())
    }
}

#[derive(Clone)]
pub struct NavigationMenuItemContext<T: Clone + PartialEq + 'static = usize> {
    pub(super) menu: NavigationMenuContext<T>,
    pub(super) value: T,
    pub(super) direction: Rc<DirectionReading>,
}

#[derive(Clone)]
pub(super) enum MemberKind<T> {
    Trigger(T),
    Link(Option<ElementId>),
}

pub(super) struct Member<T> {
    pub id: ElementId,
    pub kind: MemberKind<T>,
    pub disabled: Rc<StateCell<bool>>,
    pub geometry: Cell<Option<AnchorRect>>,
}

impl<T> Member<T> {
    fn content(&self) -> Option<ElementId> {
        match self.kind {
            MemberKind::Link(panel) => panel,
            MemberKind::Trigger(_) => None,
        }
    }
}

struct Entries<T> {
    members: HashMap<ElementId, Rc<Member<T>>>,
    panels: HashMap<ElementId, T>,
    order: Vec<Rc<Member<T>>>,
    generation: Option<u64>,
}

impl<T> Default for Entries<T> {
    fn default() -> Self {
        Self {
            members: HashMap::new(),
            panels: HashMap::new(),
            order: Vec::new(),
            generation: None,
        }
    }
}

#[derive(Clone)]
struct Configuration<T: Clone + PartialEq + 'static> {
    state: NavigationMenuState<T>,
    events: NavigationMenuEvents<T>,
    delay: Duration,
    close_delay: Duration,
}

pub(super) struct Model<T: Clone + PartialEq + 'static> {
    owner: Owner,
    root: ElementId,
    popup: ElementId,
    alive: Rc<Cell<bool>>,
    redraw: Rc<Cell<bool>>,
    config: RefCell<Option<Configuration<T>>>,
    epoch: Cell<u64>,
    bindings: Bindings,
    entries: RefCell<Entries<T>>,
    hierarchy: Weak<Hierarchy>,
    retirements: Weak<PopupRetirements>,
    nesting: Cell<(Option<u64>, bool)>,
    sources: RefCell<Vec<Rc<mount::Source<T>>>>,
    pub direction: DirectionReading,
    pub orientation: StateCell<Orientation>,
    pub active_trigger: StateCell<Option<ElementId>>,
    pub active_panel: StateCell<Option<ElementId>>,
    pub activation_direction: StateCell<ActivationDirection>,
    pub anchor: StateCell<Option<AnchorRect>>,
    pub bounds: StateCell<Option<AnchorRect>>,
    pub placement: StateCell<Option<Placement>>,
    pub presentation: Rc<super::surface::Presentation>,
    focus: focus::Focus,
    deferred_entry: RefCell<Option<focus::DeferredEntry<T>>>,
    hover: hover::Hover,
}

struct Lifetime(Rc<Cell<bool>>);
impl Drop for Lifetime {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        popup: ElementId,
        direction: DirectionReading,
        bounds: StateCell<Option<AnchorRect>>,
        placement: StateCell<Option<Placement>>,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        let hierarchy = ctx.window_shared(Hierarchy::default);
        let alive = Rc::new(Cell::new(true));
        let lease = Lifetime(alive.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        let model = Rc::new(Self {
            owner: Owner::new(ctx, root, "NavigationMenu")?,
            root: root.id(),
            popup,
            alive,
            redraw: root.get_base().get_redraw_signal(),
            config: RefCell::default(),
            epoch: Cell::new(0),
            bindings,
            entries: RefCell::default(),
            hierarchy: hierarchy.clone(),
            retirements: ctx.window_shared(PopupRetirements::default),
            nesting: Cell::default(),
            sources: RefCell::default(),
            direction,
            orientation: StateCell::new(Orientation::Horizontal),
            active_trigger: StateCell::default(),
            active_panel: StateCell::default(),
            activation_direction: StateCell::default(),
            anchor: StateCell::default(),
            bounds,
            placement,
            presentation: Rc::default(),
            focus: focus::Focus::default(),
            deferred_entry: RefCell::default(),
            hover: hover::Hover::default(),
        });
        hierarchy
            .upgrade()
            .expect("window owns Navigation Menu hierarchy")
            .register_root(ctx, root.id(), model.clone())?;
        model.install_hover(ctx)?;
        Ok(model)
    }

    pub fn nesting_change(&self, ctx: &BuildContext) -> Option<bool> {
        let generation = ctx.tree.structure_generation();
        let (current, previous) = self.nesting.get();
        if current == Some(generation) {
            return None;
        }
        let nested = self.hierarchy.upgrade()?.parent(ctx, self.root).is_some();
        self.nesting.set((Some(generation), nested));
        (previous != nested).then_some(nested)
    }

    pub fn context(self: &Rc<Self>) -> NavigationMenuContext<T> {
        NavigationMenuContext(Rc::downgrade(self))
    }

    pub fn configure(
        self: &Rc<Self>,
        ctx: &BuildContext,
        state: &NavigationMenuState<T>,
        props: &NavigationMenuProps<'_>,
        events: NavigationMenuEvents<T>,
    ) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        let now = std::time::Instant::now();
        anyhow::ensure!(
            now.checked_add(props.delay).is_some() && now.checked_add(props.close_delay).is_some(),
            "navigation menu delay is outside the native clock range",
        );
        self.retire_hover();
        self.focus.intent.set(None);
        self.bindings.clear();
        self.advance();
        self.config.replace(Some(Configuration {
            state: state.clone(),
            events,
            delay: props.delay,
            close_delay: props.close_delay,
        }));
        let orientation = self.orientation.clone();
        self.bindings.watch(&state.orientation, move |value| {
            orientation.set_if_changed(value)
        });
        let weak = self.context();
        let watch = state.value.watch(move || {
            if let Ok(model) = weak.model() {
                model.invalidate();
            }
        });
        self.bindings.on_retire(move || drop(watch));
        let menu = self.context();
        self.bindings.watch(&self.presentation.panels, move |_| {
            if let Ok(model) = menu.model() {
                model.invalidate();
            }
        });
        self.invalidate();
        Ok(())
    }

    fn config(&self) -> anyhow::Result<Configuration<T>> {
        self.config
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("NavigationMenu is not configured"))
    }

    pub fn popup_id(&self) -> ElementId {
        self.popup
    }

    pub fn invalidate(&self) {
        self.redraw.set(true);
    }

    fn advance(&self) -> u64 {
        self.deferred_entry.borrow_mut().take();
        let epoch = self.epoch.get().wrapping_add(1);
        self.epoch.set(epoch);
        epoch
    }

    pub fn request(
        &self,
        next: Option<T>,
        reason: Reason,
        trigger: Option<ElementId>,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        let mut event = NavigationMenuChangeEvent::new(reason, trigger, source);
        Ok(self.request_change(next, &mut event)? == Request::Committed)
    }

    fn request_change(
        &self,
        next: Option<T>,
        event: &mut NavigationMenuChangeEvent,
    ) -> anyhow::Result<Request> {
        let config = self.config()?;
        let prior = config.state.value.get_ref().clone();
        if prior == next {
            return Ok(Request::Committed);
        }
        let epoch = self.advance();
        let reason = event.reason;
        if let Some(change) = &config.events.on_value_change {
            change(next.as_ref(), event)?;
        }
        if event.is_canceled() || !self.alive.get() || self.epoch.get() != epoch {
            return Ok(Request::Rejected);
        }
        // A host may commit synchronously, defer a controlled update, or replace this proposal.
        // Preserve that decision instead of writing the stale uncontrolled value over it.
        if !config.state.controlled && *config.state.value.get_ref() == prior {
            config.state.value.set_if_changed(next.clone());
        }
        if *config.state.value.get_ref() == next {
            self.accept_hover_transition(reason, next.is_some());
            Ok(Request::Committed)
        } else {
            Ok(Request::Pending)
        }
    }

    pub fn register_member(
        self: &Rc<Self>,
        ctx: &BuildContext,
        id: ElementId,
        kind: MemberKind<T>,
        disabled: StateCell<bool>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        let entry = Rc::new(Member {
            id,
            kind,
            disabled: Rc::new(disabled),
            geometry: Cell::new(None),
        });
        {
            let mut entries = self.entries.borrow_mut();
            entries.members.insert(id, entry.clone());
            entries.generation = None;
        }
        let hierarchy = self.hierarchy.clone();
        if let Some(hierarchy) = hierarchy.upgrade() {
            hierarchy.register_action(id, &entry.disabled);
        }
        let action = Rc::downgrade(&entry.disabled);
        let menu = self.context();
        let lease = Rc::downgrade(&entry);
        bindings.on_retire(move || {
            if let Some(hierarchy) = hierarchy.upgrade() {
                hierarchy.retire_action(id, &action);
            }
            if let Ok(model) = menu.model() {
                let mut entries = model.entries.borrow_mut();
                if entries
                    .members
                    .get(&id)
                    .is_some_and(|entry| lease.ptr_eq(&Rc::downgrade(entry)))
                {
                    entries.members.remove(&id);
                    entries.generation = None;
                    model.invalidate();
                }
            }
        });
        self.invalidate();
        Ok(())
    }

    pub fn register_panel(
        self: &Rc<Self>,
        ctx: &BuildContext,
        id: ElementId,
        value: T,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        anyhow::ensure!(
            !self
                .entries
                .borrow()
                .panels
                .iter()
                .any(|(other, key)| *other != id && *key == value),
            "a navigation menu value can own only one content panel",
        );
        self.entries.borrow_mut().panels.insert(id, value);
        let menu = self.context();
        bindings.on_retire(move || {
            if let Ok(model) = menu.model() {
                model.entries.borrow_mut().panels.remove(&id);
                model.invalidate();
            }
        });
        self.invalidate();
        Ok(())
    }

    fn member(&self, id: ElementId) -> Option<Rc<Member<T>>> {
        self.entries.borrow().members.get(&id).cloned()
    }

    pub fn measure_trigger(&self, id: ElementId, bounds: Option<AnchorRect>) {
        if let Some(member) = self.member(id) {
            member.geometry.set(bounds);
            if self.active_trigger.get_val() == Some(id) {
                self.anchor.set_if_changed(bounds);
            }
        }
    }

    fn refresh_order(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let generation = ctx.tree.structure_generation();
        let mut entries = self.entries.borrow_mut();
        if entries.generation == Some(generation) {
            return Ok(());
        }
        let mut stack = vec![self.root];
        let mut order = Vec::with_capacity(entries.members.len());
        while let Some(id) = stack.pop() {
            if let Some(entry) = entries.members.get(&id) {
                order.push(entry.clone());
            }
            let node = ctx.tree.node(id)?;
            let start = stack.len();
            stack.extend(node.child_ids());
            stack[start..].reverse();
        }
        entries.order = order;
        entries.generation = Some(generation);
        Ok(())
    }

    pub fn prepare(self: &Rc<Self>, ctx: &mut BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        self.direction.prepare(ctx)?;
        let Ok(config) = self.config() else {
            return Ok(());
        };
        self.refresh_order(ctx)?;
        let value = config.state.value.get_ref().clone();
        if self.sync_sources(ctx, value.as_ref())? {
            return Ok(());
        }
        let (member, panel) = value.as_ref().map_or((None, None), |value| {
            let entries = self.entries.borrow();
            let member = entries
                .order
                .iter()
                .find(|entry| {
                    matches!(&entry.kind, MemberKind::Trigger(key) if key == value)
                        && ctx.tree.node(entry.id).is_ok_and(|node| node.is_visible())
                })
                .cloned();
            let panel = entries
                .panels
                .iter()
                .find_map(|(id, key)| (key == value).then_some(*id));
            (member, panel)
        });
        let old = self.active_trigger.get_val();
        let next = member.as_ref().map(|entry| entry.id);
        let bounds = member.and_then(|entry| entry.geometry.get());
        if old.is_some() && next.is_none() {
            self.accept_hover_transition(Reason::Programmatic, false);
        }
        self.focus_switch(ctx, old, next);
        let direction = self.activation_direction(old, next, bounds);
        batch(|| {
            self.active_trigger.set_if_changed(next);
            self.active_panel.set_if_changed(panel);
            self.activation_direction.set_if_changed(direction);
            if next.is_some() {
                self.anchor.set_if_changed(bounds);
            }
        });
        self.sync_focus_scope(ctx, next.zip(panel).map(|(trigger, _)| trigger));
        Ok(())
    }

    fn activation_direction(
        &self,
        old: Option<ElementId>,
        next: Option<ElementId>,
        bounds: Option<AnchorRect>,
    ) -> ActivationDirection {
        if next.is_none() {
            return ActivationDirection::None;
        }
        if old == next {
            return self.activation_direction.get_val();
        }
        let Some((from, to)) = old
            .and_then(|id| self.member(id))
            .and_then(|entry| entry.geometry.get())
            .zip(bounds)
        else {
            return ActivationDirection::None;
        };
        match self.orientation.get_val() {
            Orientation::Horizontal if to.x > from.x => ActivationDirection::Right,
            Orientation::Horizontal if to.x < from.x => ActivationDirection::Left,
            Orientation::Vertical if to.y > from.y => ActivationDirection::Down,
            Orientation::Vertical if to.y < from.y => ActivationDirection::Up,
            _ => ActivationDirection::None,
        }
    }

    pub fn completion(&self, open: bool) -> anyhow::Result<()> {
        if self.alive.get()
            && let Ok(config) = self.config()
            && let Some(callback) = config.events.on_open_change_complete
        {
            callback(open)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Request {
    Rejected,
    Pending,
    Committed,
}
