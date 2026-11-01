use gfx_ui::{build::BuildContext, ids::ElementId, layout::LayoutTreeScope};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};
struct Inner {
    alive: Cell<bool>,
    window: LayoutTreeScope,
    owner: ElementId,
    paragraph_spacing: f32,
}
/// Weak, window-local descendant recipe from a content container. It does not retain that
/// container or its application body, and applies only within the actual native ancestry.
#[derive(Clone)]
pub struct ProseContext(Weak<Inner>);
pub(crate) struct ProseScope(Rc<Inner>);
struct Retirement(Rc<Inner>);
impl Drop for Retirement {
    fn drop(&mut self) {
        self.0.alive.set(false);
    }
}
impl ProseScope {
    pub fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        paragraph_spacing: f32,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(
            paragraph_spacing.is_finite(),
            "paragraph spacing must be finite"
        );
        let scope = Self(Rc::new(Inner {
            alive: Cell::new(true),
            window: ctx.tree.scope().clone(),
            owner,
            paragraph_spacing,
        }));
        let retirement = Retirement(scope.0.clone());
        // The cleanup lease also retires on window/context destruction, even if a retained
        // component keeps the scope object alive and no explicit node-removal callback runs.
        ctx.on_unmount(owner, move |_| {
            drop(retirement);
            Ok(())
        })?;
        Ok(scope)
    }
    pub fn context(&self) -> ProseContext {
        ProseContext(Rc::downgrade(&self.0))
    }
}
impl ProseContext {
    pub fn is_alive(&self) -> bool {
        self.0.upgrade().is_some_and(|scope| scope.alive.get())
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let scope = self
            .0
            .upgrade()
            .filter(|scope| scope.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Prose context has retired"))?;
        anyhow::ensure!(
            scope.window == *ctx.tree.scope(),
            "Prose context belongs to another window"
        );
        Ok(())
    }
    pub(super) fn applies(&self, ctx: &BuildContext, id: ElementId) -> anyhow::Result<bool> {
        Ok(self.descendant_scope(ctx, id)?.is_some())
    }
    fn descendant_scope(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<Option<Rc<Inner>>> {
        let Some(scope) = self.0.upgrade().filter(|scope| scope.alive.get()) else {
            return Ok(None);
        };
        anyhow::ensure!(
            scope.window == *ctx.tree.scope(),
            "Prose context belongs to another window"
        );
        let descendant = ctx
            .tree
            .node(id)?
            .ancestors()
            .skip(1)
            .any(|node| node.id() == scope.owner);
        Ok(descendant.then_some(scope))
    }
    pub(super) fn paragraph_spacing(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<f32> {
        Ok(self
            .descendant_scope(ctx, id)?
            .map_or(0.0, |scope| scope.paragraph_spacing))
    }
}
