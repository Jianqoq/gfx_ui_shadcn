//! Nonvisual multi-root composition for a DirectionProvider's fragment children.
use super::Direction;
use crate::scoped::ProviderRoots;
use gfx_ui::{
    build::{BuildContext, Widget},
    var::StateCell,
};

/// Supplies one direction to several disjoint native roots without adding a container.
/// Keep this handle with a live native owner and call prepare before layout. The owner controls
/// lifetime only; roots need not be its descendants. Each root includes its logical descendants,
/// including portals. An ordinary DirectionProvider on a selected root is an inner provider.
///
/// Use nested to express same-root scope nesting explicitly. Unrelated scopes cannot share a
/// physical root, and one scope cannot select both an ancestor and its descendant.
/// Removing a root or dropping the scope restores its nearest surrounding context at preparation.
pub struct DirectionScope(ProviderRoots<Direction>);
impl DirectionScope {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Ok(Self(ProviderRoots::new(ctx, owner)?))
    }
    /// Creates an independent owner-bound nested scope. Omitted direction resets it to LTR.
    /// It retains only parent ordering metadata, never the parent's source or native widget.
    pub fn nested(
        &self,
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        Ok(Self(self.0.nested(ctx, owner)?))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        direction: Option<&StateCell<Direction>>,
    ) -> gfx_ui::errors::Result<()> {
        self.0.configure(ctx, direction)
    }
    pub fn add_root(
        &self,
        ctx: &mut BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        self.0.add_root(ctx, root)
    }
    pub fn remove_root(
        &self,
        ctx: &BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        self.0.remove_root(ctx, root)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.prepare(ctx)
    }
}
