//! Foreground paint projection preserves authored layout, hit order and semantic children.
use gfx_ui::{
    build::{BuildContext, FrameWidget},
    elements::{
        DynChildId, DynChildrenHandle, DynMutationError, DynMutationOutcome, DynMutationTicket,
    },
    var::State,
};
use std::{cell::RefCell, collections::HashSet, rc::Rc};
#[derive(Clone, Default)]
pub(super) struct Layers {
    badges: Rc<RefCell<HashSet<DynChildId>>>,
    pub foreground: State<Vec<DynChildId>>,
    pub outline: Rc<RefCell<Option<DynChildId>>>,
    committed: Rc<RefCell<Vec<DynChildId>>>,
}
impl Layers {
    pub fn commit(&self, order: &[DynChildId]) {
        // A reservation absent from this commit may belong to a later safe phase. Only
        // retire keys that actually left the previous committed order.
        let previous = self.committed.replace(order.to_vec());
        {
            let mut badges = self.badges.borrow_mut();
            for id in previous {
                if !order.contains(&id) {
                    badges.remove(&id);
                }
            }
        }
        let outline = *self.outline.borrow();
        let badges = self.badges.borrow();
        let next = outline
            .into_iter()
            .filter(|id| order.contains(id))
            .chain(order.iter().copied().filter(|id| badges.contains(id)))
            .collect::<Vec<_>>();
        drop(badges);
        self.foreground.set_if_changed(next);
    }
}
#[derive(Clone)]
pub struct AvatarChildrenHandle {
    pub(super) host: DynChildrenHandle,
    pub(super) layers: Layers,
}
impl AvatarChildrenHandle {
    pub fn push_with<W, F>(
        &self,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let (id, ticket) = self.host.push_with(setup)?;
        if std::any::TypeId::of::<W>() == std::any::TypeId::of::<super::AvatarBadge>() {
            self.layers.badges.borrow_mut().insert(id);
            let layers = self.layers.clone();
            ticket.on_complete(move |result| {
                if matches!(result, DynMutationOutcome::Rejected { .. }) {
                    layers.badges.borrow_mut().remove(&id);
                }
            });
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{
        build::Widget,
        elements::{DynChildren, Rect},
        testing::with_build_context,
    };
    #[test]
    fn a_pending_badge_survives_an_unrelated_earlier_structural_commit() {
        with_build_context(|ctx| {
            let host = DynChildren::build(ctx).unwrap();
            let layers = Layers::default();
            let (id, _) = host.handle().push_with::<Rect, _>(|_, _| Ok(())).unwrap();
            layers.badges.borrow_mut().insert(id);
            layers.commit(&[]);
            layers.commit(&[id]);
            assert_eq!(*layers.foreground.get_ref(), vec![id]);
        });
    }
}
