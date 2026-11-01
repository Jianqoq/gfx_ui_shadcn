//! Typed queued composition backed by gfx_ui's authoritative, committed child order.
use super::{
    ButtonGroupGeometry, ButtonGroupItem, ButtonGroupItemKind, ButtonGroupMember, Orientation,
};
use gfx_ui::{
    build::{BuildContext, FrameWidget},
    elements::{
        DynChildId, DynChildrenHandle, DynMutationError, DynMutationOutcome, DynMutationTicket,
    },
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
#[derive(Clone)]
pub(super) struct Model(Rc<Inner>);
struct Inner {
    alive: Cell<bool>,
    order: RefCell<Vec<DynChildId>>,
    items: RefCell<HashMap<DynChildId, ButtonGroupItem>>,
    orientation: Cell<Orientation>,
    radius: Cell<f32>,
    gap: StateCell<f32>,
    foreground: StateCell<Option<DynChildId>>,
}
impl Default for Model {
    fn default() -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            order: RefCell::default(),
            items: RefCell::default(),
            orientation: Cell::default(),
            radius: Cell::new(10.0),
            gap: StateCell::new(0.0),
            foreground: StateCell::default(),
        }))
    }
}
impl Model {
    pub(super) fn foreground(&self) -> &StateCell<Option<DynChildId>> {
        &self.0.foreground
    }
    pub(super) fn gap(&self) -> StateCell<f32> {
        self.0.gap.clone()
    }
    pub(super) fn set_orientation(&self, orientation: Orientation) {
        if self.0.alive.get() && self.0.orientation.replace(orientation) != orientation {
            self.refresh();
        }
    }
    pub(super) fn set_radius(&self, radius: f32) {
        if self.0.alive.get() && self.0.radius.replace(radius) != radius {
            self.refresh();
        }
    }
    pub(super) fn commit(&self, order: &[DynChildId]) {
        if !self.0.alive.get() {
            return;
        }
        let old = self.0.order.replace(order.to_vec());
        let retired = {
            let mut items = self.0.items.borrow_mut();
            old.into_iter()
                .filter(|id| !order.contains(id))
                .filter_map(|id| items.remove(&id))
                .collect::<Vec<_>>()
        };
        for item in retired {
            item.retire();
        }
        self.refresh();
    }
    fn refresh(&self) {
        if !self.0.alive.get() {
            return;
        }
        // Never hold a container borrow while publishing: an observer may enqueue another child.
        let items = {
            let order = self.0.order.borrow();
            let map = self.0.items.borrow();
            order
                .iter()
                .filter_map(|id| map.get(id).cloned())
                .collect::<Vec<_>>()
        };
        let count = items
            .iter()
            .filter(|i| i.kind() != ButtonGroupItemKind::Plain)
            .count();
        let mut slot = 0;
        batch(|| {
            self.0.gap.set_if_changed(
                if items
                    .iter()
                    .any(|i| i.kind() == ButtonGroupItemKind::NestedGroup)
                {
                    8.0
                } else {
                    0.0
                },
            );
            for item in items {
                let joined = item.kind() != ButtonGroupItemKind::Plain;
                item.publish(ButtonGroupGeometry {
                    joined,
                    orientation: self.0.orientation.get(),
                    first: joined && slot == 0,
                    last: joined && slot + 1 == count,
                    end_radius: self.0.radius.get(),
                });
                if joined {
                    slot += 1
                }
            }
        });
    }
    pub(super) fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.order.borrow_mut().clear();
        let items = std::mem::take(&mut *self.0.items.borrow_mut());
        for item in items.into_values() {
            item.retire();
        }
        self.0.foreground.set_if_changed(None);
    }
}
#[derive(Clone)]
pub struct ButtonGroupHandle {
    pub(super) host: DynChildrenHandle,
    pub(super) model: Model,
}
enum Place {
    End,
    At(usize),
    Replace(DynChildId),
}
impl ButtonGroupHandle {
    pub fn child_ids(&self) -> Vec<DynChildId> {
        self.model.0.order.borrow().clone()
    }
    /// Includes a pending reservation, but its geometry is unjoined until its structural commit.
    pub fn item(&self, id: DynChildId) -> Option<ButtonGroupItem> {
        self.model.0.items.borrow().get(&id).cloned()
    }
    pub fn push_with<W, F>(
        &self,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + ButtonGroupMember + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.member(Place::End, setup)
    }
    pub fn insert_with<W, F>(
        &self,
        index: usize,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + ButtonGroupMember + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.member(Place::At(index), setup)
    }
    pub fn replace_with<W, F>(
        &self,
        old: DynChildId,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + ButtonGroupMember + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.member(Place::Replace(old), setup)
    }
    fn member<W, F>(
        &self,
        place: Place,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + ButtonGroupMember + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.queue::<W, _>(
            place,
            W::button_group_kind(),
            W::manages_group_focus(),
            move |w, ctx, item| {
                w.set_button_group_item(item);
                setup(w, ctx)
            },
        )
    }
    /// Retain arbitrary content without a data-slot; it keeps normal focus and painter promotion.
    pub fn push_plain_with<W, F>(
        &self,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.queue(
            Place::End,
            ButtonGroupItemKind::Plain,
            false,
            move |w, ctx, _| setup(w, ctx),
        )
    }
    fn queue<W, F>(
        &self,
        place: Place,
        kind: ButtonGroupItemKind,
        managed_focus: bool,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + 'static,
        F: for<'a> FnOnce(
                &mut Box<W>,
                &mut BuildContext<'a>,
                ButtonGroupItem,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let item = ButtonGroupItem::new(kind, &self.model.0.foreground);
        let child = item.clone();
        let setup = move |w: &mut Box<W>, ctx: &mut BuildContext<'_>| {
            setup(w, ctx, child.clone())?;
            child.attach(ctx, w.as_mut(), managed_focus)
        };
        let result = match place {
            Place::End => self.host.push_with(setup),
            Place::At(index) => self.host.insert_with(index, setup),
            Place::Replace(old) => self.host.replace_with(old, setup),
        }?;
        let (id, ticket) = result;
        item.set_key(id);
        self.model.0.items.borrow_mut().insert(id, item);
        let model = self.model.clone();
        ticket.on_complete(move |outcome| {
            if matches!(outcome, DynMutationOutcome::Rejected { .. }) {
                let item = model.0.items.borrow_mut().remove(&id);
                if let Some(item) = item {
                    item.retire();
                }
            }
        });
        Ok((id, ticket))
    }
    pub fn remove(&self, id: DynChildId) -> Result<DynMutationTicket, DynMutationError> {
        self.host.remove(id)
    }
    pub fn move_child(
        &self,
        id: DynChildId,
        index: usize,
    ) -> Result<DynMutationTicket, DynMutationError> {
        self.host.move_child(id, index)
    }
    pub fn clear(&self) -> Result<DynMutationTicket, DynMutationError> {
        self.host.clear()
    }
}
