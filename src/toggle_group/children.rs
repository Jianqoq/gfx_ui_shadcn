use super::{ToggleGroupItem, member::Member, model::Model};
use gfx_ui::{
    build::{BuildContext, FrameWidget, Widget},
    elements::{
        DynChildId, DynChildrenHandle, DynMutationError, DynMutationOutcome, DynMutationTicket,
    },
};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ITEM_VALUE: AtomicU64 = AtomicU64::new(1);

/// Selection value for one ToggleGroupItem. An empty string follows the same policy as Automatic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ToggleGroupItemValue {
    /// Generate an opaque value for this retained item.
    #[default]
    Automatic,
    /// Use the supplied value when it is nonempty.
    Explicit(String),
}

impl<T: Into<String>> From<T> for ToggleGroupItemValue {
    fn from(value: T) -> Self {
        Self::Explicit(value.into())
    }
}

impl ToggleGroupItemValue {
    fn resolve(self) -> String {
        if let Self::Explicit(value) = self
            && !value.is_empty()
        {
            return value;
        }
        let id = NEXT_ITEM_VALUE
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("ToggleGroup item identity space exhausted");
        format!("base-ui-native-{id}")
    }
}

#[derive(Clone)]
pub struct ToggleGroupHandle {
    pub(super) host: DynChildrenHandle,
    pub(super) model: Model,
}
enum Place {
    End,
    At(usize),
    Replace(DynChildId),
}
impl ToggleGroupHandle {
    pub fn child_ids(&self) -> Vec<DynChildId> {
        self.model.order()
    }
    /// Add an item with an explicit or automatically generated selection value.
    pub fn push_with<F>(
        &self,
        value: impl Into<ToggleGroupItemValue>,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        F: for<'a> FnOnce(
                &mut Box<ToggleGroupItem>,
                &mut BuildContext<'a>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.queue(Place::End, value.into(), setup)
    }
    /// Insert an item with an explicit or automatically generated selection value.
    pub fn insert_with<F>(
        &self,
        index: usize,
        value: impl Into<ToggleGroupItemValue>,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        F: for<'a> FnOnce(
                &mut Box<ToggleGroupItem>,
                &mut BuildContext<'a>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.queue(Place::At(index), value.into(), setup)
    }
    /// Replace an item, allocating a fresh value if the replacement uses an automatic value.
    pub fn replace_with<F>(
        &self,
        id: DynChildId,
        value: impl Into<ToggleGroupItemValue>,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        F: for<'a> FnOnce(
                &mut Box<ToggleGroupItem>,
                &mut BuildContext<'a>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.queue(Place::Replace(id), value.into(), setup)
    }
    fn queue<F>(
        &self,
        place: Place,
        value: ToggleGroupItemValue,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        F: for<'a> FnOnce(
                &mut Box<ToggleGroupItem>,
                &mut BuildContext<'a>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        // Resolve at reservation. Reconfiguration and reordering retain the same Member.
        let item = Member::new(&self.model, value.resolve());
        let member = item.clone();
        let factory = move |toggle: &mut Box<ToggleGroupItem>, ctx: &mut BuildContext<'_>| {
            toggle.group = Some(member.clone());
            setup(toggle, ctx)?;
            member.attach(ctx, toggle.id())
        };
        let (id, ticket) = match place {
            Place::End => self.host.push_with(factory),
            Place::At(i) => self.host.insert_with(i, factory),
            Place::Replace(id) => self.host.replace_with(id, factory),
        }?;
        item.set_key(id);
        self.model.reserve(id, item);
        let model = self.model.clone();
        ticket.on_complete(move |outcome| {
            if matches!(outcome, DynMutationOutcome::Rejected { .. }) {
                model.reject(id)
            }
        });
        Ok((id, ticket))
    }
    /// Retain arbitrary direct native content outside roving membership.
    pub fn push_plain_with<W, F>(
        &self,
        setup: F,
    ) -> Result<(DynChildId, DynMutationTicket), DynMutationError>
    where
        W: FrameWidget + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.host.push_with(setup)
    }
    pub fn move_child(
        &self,
        id: DynChildId,
        index: usize,
    ) -> Result<DynMutationTicket, DynMutationError> {
        self.host.move_child(id, index)
    }
    pub fn remove(&self, id: DynChildId) -> Result<DynMutationTicket, DynMutationError> {
        self.host.remove(id)
    }
    pub fn clear(&self) -> Result<DynMutationTicket, DynMutationError> {
        self.host.clear()
    }
}
