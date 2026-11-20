//! Physical source ancestry is distinct from retained component/context ownership.
use super::{Provider, Reading};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Boundary {
    #[default]
    None,
    Detached,
    Root,
}

/// A source styling group keeps its identity when a caller changes data-slot.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamedGroup {
    Message,
}

/// The source Portal has no element at its logical owner; its surface starts a
/// separate physical tree. Keep both leases alive through placement rebindings.
pub(crate) struct Portal {
    _owner: Provider,
    _surface: Provider,
}
impl Portal {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        surface: &impl Widget,
    ) -> anyhow::Result<Self> {
        ctx.validate_widget_owner(owner)?;
        ctx.validate_widget_owner(surface)?;
        anyhow::ensure!(
            owner.id() != surface.id(),
            "A source Portal needs a distinct surface"
        );
        let owner = Provider::boundary(ctx, owner, Boundary::Detached)?;
        let surface = Provider::boundary(ctx, surface, Boundary::Root)?;
        Ok(Self {
            _owner: owner,
            _surface: surface,
        })
    }
}
impl Provider {
    pub(crate) fn set_named_group(&self, group: NamedGroup) {
        if self.0.named_group.replace(Some(group)) != Some(group)
            && let Some(index) = self.0.index.upgrade()
        {
            index.changed();
        }
    }

    fn boundary(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        boundary: Boundary,
    ) -> anyhow::Result<Self> {
        let provider = Self::new(ctx, owner)?;
        provider.0.boundary.set(boundary);
        if let Some(index) = provider.0.index.upgrade() {
            index.presence_changed();
        }
        Ok(provider)
    }
}
impl Reading {
    pub(crate) fn has_named_group(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        group: NamedGroup,
    ) -> bool {
        self.0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
            .is_some_and(|index| {
                index.entries.borrow().get(&id).is_some_and(|providers| {
                    providers
                        .values()
                        .filter_map(std::rc::Weak::upgrade)
                        .any(|entry| entry.alive.get() && entry.named_group.get() == Some(group))
                })
            })
    }

    /// Includes the starting node and the physical root, but never crosses a
    /// Portal. No allocation; callers cache results by topology/source revision.
    pub(crate) fn source_ancestors<'a>(
        &self,
        ctx: &'a BuildContext,
        id: ElementId,
    ) -> gfx_ui::errors::Result<impl Iterator<Item = ElementId> + use<'a>> {
        let index = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope());
        let mut ended = index.is_none();
        Ok(ctx.tree.node(id)?.ancestors().map_while(move |node| {
            if ended {
                return None;
            }
            let index = index.as_ref().unwrap();
            let boundary = index.boundary(node.id());
            ended = boundary != Boundary::None;
            (boundary != Boundary::Detached).then_some(node.id())
        }))
    }
}
#[cfg(test)]
mod tests;
