//! Window-owned headless provider. Retained handles never retain native content widgets.
use super::{
    controller::Controller,
    geometry::{Row, Scrollable, Visibility},
    observation::Observer,
    types::*,
};
use crate::owner::Owner;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::GeometryHandle,
    ids::ElementId,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(super) struct Inner {
    pub owner: Owner,
    owner_id: ElementId,
    publication: Cell<u64>,
    pending_items: RefCell<Vec<(ElementId, String)>>,
    pending_content: RefCell<Vec<(ElementId, ElementId)>>,
    pub alive: Cell<bool>,
    pub model: RefCell<Controller<ElementId>>,
    pub targets: RefCell<HashMap<ElementId, Row<ElementId>>>,
    pub geometries: RefCell<HashMap<ElementId, GeometryHandle>>,
    pub active_viewport: Cell<Option<ElementId>>,
    pub tail: StateCell<(f32, f32)>,
    pub autoscrolling: StateCell<bool>,
    pub requested: Cell<Option<ScrollRequest>>,
    pub edges: StateCell<Scrollable>,
    pub pending_default: StateCell<bool>,
    pub visibility: State<Visibility>,
    pub observer: RefCell<Option<Observer>>,
    pub visibility_readers: Cell<usize>,
    pub content: Cell<Option<ElementId>>,
    pub spacer: Cell<Option<ElementId>>,
    pub redraw: Rc<Cell<bool>>,
}
struct Lifetime(Rc<Inner>);
impl Drop for Lifetime {
    fn drop(&mut self) {
        self.0.alive.set(false);
        self.0
            .publication
            .set(self.0.publication.get().wrapping_add(1));
        self.0.requested.set(None);
        self.0.pending_items.borrow_mut().clear();
        self.0.pending_content.borrow_mut().clear();
        self.0.targets.borrow_mut().clear();
        self.0.geometries.borrow_mut().clear();
        self.0.active_viewport.set(None);
        self.0.observer.take();
        // Independently owned controls can outlive this provider. Clear edge availability
        // so their focus and hit policies retire together with the command source.
        self.0.edges.set_if_changed(Scrollable::default());
        self.0.visibility.set_if_changed(Visibility::default());
    }
}
#[derive(Clone)]
pub struct MessageScrollerProvider(pub(super) Rc<Inner>);
impl MessageScrollerProvider {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        options: Options,
    ) -> gfx_ui::errors::Result<Self> {
        ctx.validate_owner(owner.id())?;
        let model = Controller::new(options)?;
        let pending_default = StateCell::new(model.pending_default());
        let inner = Rc::new(Inner {
            owner: Owner::new(ctx, owner, "Message Scroller provider")?,
            owner_id: owner.id(),
            publication: Cell::new(0),
            pending_items: RefCell::default(),
            pending_content: RefCell::default(),
            alive: Cell::new(true),
            model: RefCell::new(model),
            targets: RefCell::default(),
            geometries: RefCell::default(),
            active_viewport: Cell::new(None),
            tail: StateCell::new((0., 0.)),
            autoscrolling: StateCell::new(false),
            requested: Cell::new(None),
            edges: StateCell::default(),
            pending_default,
            visibility: State::new(Visibility::default()),
            observer: RefCell::default(),
            visibility_readers: Cell::new(0),
            content: Cell::new(None),
            spacer: Cell::new(None),
            redraw: owner.get_base().get_redraw_signal(),
        });
        let lifetime = Lifetime(inner.clone());
        ctx.on_unmount(owner.id(), move |_| {
            drop(lifetime);
            Ok(())
        })?;
        Ok(Self(inner))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.ensure_alive()?;
        self.0.owner.validate(ctx)
    }
    fn ensure_alive(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "Message Scroller provider has retired");
        Ok(())
    }
    pub fn configure(&self, options: Options) -> anyhow::Result<()> {
        self.ensure_alive()?;
        let previous = self.0.model.borrow().options();
        if previous == options {
            return Ok(());
        }
        let request = self.0.model.borrow_mut().set_options(options)?;
        if self.0.active_viewport.get().is_some()
            && self.0.visibility_readers.get() > 0
            && (previous.scroll_margin, previous.previous_item_peek)
                != (options.scroll_margin, options.previous_item_peek)
        {
            self.0.redraw.set(true);
        }
        self.enqueue(request);
        Ok(())
    }
    pub fn options(&self) -> anyhow::Result<Options> {
        self.ensure_alive()?;
        Ok(self.0.model.borrow().options())
    }
    pub fn scrollable(&self) -> anyhow::Result<Scrollable> {
        self.ensure_alive()?;
        Ok(self.0.edges.get_val())
    }
    pub fn scroll_to_start(&self, behavior: Behavior) -> anyhow::Result<bool> {
        self.ensure_alive()?;
        let request = self.0.model.borrow_mut().scroll_to_start(behavior);
        let accepted = request.is_some();
        self.enqueue(request);
        Ok(accepted)
    }
    pub fn scroll_to_end(&self, behavior: Behavior) -> anyhow::Result<bool> {
        self.ensure_alive()?;
        let request = self.0.model.borrow_mut().scroll_to_end(behavior);
        let accepted = request.is_some();
        self.enqueue(request);
        Ok(accepted)
    }
    pub fn scroll_to_message(&self, id: &str, options: ScrollOptions) -> anyhow::Result<bool> {
        self.ensure_alive()?;
        let targets = self.0.targets.borrow();
        let command = self
            .0
            .model
            .borrow_mut()
            .scroll_to_message(id, options, |key| targets.get(key).cloned())?;
        drop(targets);
        if let Command::Scroll(request) = command {
            self.enqueue(Some(request));
        }
        self.publish();
        Ok(command.accepted())
    }
    pub fn visibility(&self) -> anyhow::Result<MessageScrollerVisibility> {
        self.ensure_alive()?;
        let readers = self.0.visibility_readers.get();
        self.0
            .visibility_readers
            .set(readers.checked_add(1).ok_or_else(|| {
                anyhow::anyhow!("Message Scroller visibility subscriptions exhausted")
            })?);
        if readers == 0 {
            if self.0.active_viewport.get().is_some() {
                *self.0.observer.borrow_mut() = Some(Observer::default());
                self.0.redraw.set(true);
            } else {
                self.publish();
            }
        }
        Ok(MessageScrollerVisibility(self.clone()))
    }
    pub(super) fn enqueue(&self, request: Option<ScrollRequest>) {
        if let Some(request) = request {
            self.0.requested.set(Some(request));
            self.0.redraw.set(true);
        }
        self.publish();
    }
    pub(super) fn publish_viewport(&self, visibility: Option<Visibility>) {
        // Only a settled viewport can publish this geometry. Commands and new subscribers
        // can update edges while a measured layout is still waiting on its scroll effect.
        let viewport = self.0.active_viewport.get();
        let (pending, options) = {
            let model = self.0.model.borrow();
            (model.pending_default(), model.options())
        };
        self.0.pending_default.set_if_changed(pending);
        self.publish();
        if let Some(visibility) = visibility
            && self.0.alive.get()
            && self.0.active_viewport.get() == viewport
            && self.0.visibility_readers.get() > 0
        {
            let current = self.0.model.borrow().options();
            if (current.scroll_margin, current.previous_item_peek)
                == (options.scroll_margin, options.previous_item_peek)
            {
                self.0.visibility.set_if_changed(visibility);
            }
        }
    }
    pub(super) fn publish(&self) {
        let generation = self.0.publication.get().wrapping_add(1);
        self.0.publication.set(generation);
        // Reactive callbacks can synchronously issue commands. Release the model borrow
        // before notifying and let a newer nested publication supersede the remaining fields.
        let (edges, visibility) = {
            let model = self.0.model.borrow();
            let options = model.options();
            let visibility = (self.0.active_viewport.get().is_none()
                && self.0.visibility_readers.get() > 0)
                .then(|| {
                    model.layout().map_or_else(Visibility::default, |layout| {
                        layout.visibility(options.scroll_margin, options.previous_item_peek)
                    })
                });
            (model.scrollable(), visibility)
        };
        self.0.edges.set_if_changed(edges);
        if self.0.publication.get() == generation
            && self.0.alive.get()
            && let Some(visibility) = visibility
        {
            self.0.visibility.set_if_changed(visibility);
        }
    }
    pub(super) fn register(
        &self,
        ctx: &BuildContext,
        id: &str,
        key: ElementId,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        ctx.validate_owner(key)?;
        if id.is_empty() {
            return Ok(());
        }
        // A candidate may read an existing provider but cannot publish its refs into that
        // committed provider. Commit only after candidate adoption; rollback then loses no
        // previous duplicate-id winner. Native identities remain the unregister guard.
        if ctx.validate_owner(self.0.owner_id).is_ok() {
            self.commit_item(id.to_owned(), key);
        } else {
            let mut pending = self.0.pending_items.borrow_mut();
            pending.retain(|(candidate, _)| *candidate != key);
            pending.push((key, id.to_owned()));
        }
        self.0.redraw.set(true);
        Ok(())
    }
    fn commit_item(&self, id: String, key: ElementId) {
        let mut model = self.0.model.borrow_mut();
        if let Some(observer) = self.0.observer.borrow_mut().as_mut() {
            observer.register(&id, model.registered_key(&id).copied(), key);
        }
        model.register(id, key);
    }
    pub(super) fn unregister(&self, id: &str, key: ElementId) {
        self.0
            .pending_items
            .borrow_mut()
            .retain(|(candidate, _)| *candidate != key);
        let mut model = self.0.model.borrow_mut();
        if let Some(observer) = self.0.observer.borrow_mut().as_mut() {
            observer.unregister(id, key, model.registered_key(id) == Some(&key));
        }
        model.unregister(id, &key);
        self.0.targets.borrow_mut().remove(&key);
        self.0.redraw.set(true);
    }
    pub(super) fn bind_content(
        &self,
        ctx: &BuildContext,
        content: ElementId,
        spacer: ElementId,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        ctx.validate_owner(content)?;
        if ctx.validate_owner(self.0.owner_id).is_ok() {
            self.0.content.set(Some(content));
            self.0.spacer.set(Some(spacer));
        } else {
            let mut pending = self.0.pending_content.borrow_mut();
            pending.retain(|(key, _)| *key != content);
            pending.push((content, spacer));
        }
        Ok(())
    }
    pub(super) fn detach_content(&self, content: ElementId) {
        self.0
            .pending_content
            .borrow_mut()
            .retain(|(key, _)| *key != content);
        if self.0.content.get() == Some(content) {
            self.0.content.set(None);
            self.0.spacer.set(None);
        }
    }
    pub(super) fn commit_registrations(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        if ctx.validate_owner(self.0.owner_id).is_err() {
            return Ok(());
        }
        let pending = std::mem::take(&mut *self.0.pending_items.borrow_mut());
        for (key, id) in pending {
            if ctx.tree.has_node(key) {
                self.commit_item(id, key);
            }
        }
        // Separate batches can adopt an earlier Content and reject a later one in the same
        // safe phase. Preserve the earlier pending ref instead of overwriting one scalar slot.
        let pending = std::mem::take(&mut *self.0.pending_content.borrow_mut());
        for (content, spacer) in pending {
            if ctx.tree.has_node(content) && ctx.tree.has_node(spacer) {
                self.0.content.set(Some(content));
                self.0.spacer.set(Some(spacer));
            }
        }
        Ok(())
    }
    pub(super) fn can_publish(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        self.validate(ctx)?;
        Ok(ctx.validate_owner(self.0.owner_id).is_ok())
    }
    pub(super) fn clear_viewport(&self, id: ElementId) {
        if self.0.active_viewport.get() == Some(id) {
            self.0.active_viewport.set(None);
            self.0.observer.take();
            self.0.model.borrow_mut().clear_layout();
            self.0.targets.borrow_mut().clear();
            self.0.requested.set(None);
            self.0.tail.set_if_changed((0., 0.));
            self.0.autoscrolling.set_if_changed(false);
            self.publish();
        }
    }
    pub(super) fn user_scroll_intent(&self) {
        self.0.model.borrow_mut().user_scroll_intent();
        self.0.requested.set(None);
    }
    pub(super) fn downgrade(&self) -> Weak<Inner> {
        Rc::downgrade(&self.0)
    }
}
/// A lazy visibility subscription. Dropping the last reader clears the snapshot; repainting
/// an unchanged viewport does not create or retain an observer on behalf of absent consumers.
pub struct MessageScrollerVisibility(MessageScrollerProvider);
impl MessageScrollerVisibility {
    pub fn snapshot(&self) -> anyhow::Result<Visibility> {
        self.0.ensure_alive()?;
        Ok(self.0.0.visibility.get().borrow().clone())
    }
}
impl Drop for MessageScrollerVisibility {
    fn drop(&mut self) {
        let inner = &self.0.0;
        inner
            .visibility_readers
            .set(inner.visibility_readers.get() - 1);
        if inner.visibility_readers.get() == 0 {
            inner.observer.take();
            inner.visibility.set(Visibility::default());
        }
    }
}
