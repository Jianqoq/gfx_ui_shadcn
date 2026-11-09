//! Native ownership is window-scoped; a live numeric node ID alone is not sufficient proof.
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
};
use std::{cell::Cell, rc::Rc};
pub(crate) struct Owner {
    id: ElementId,
    scope: LayoutTreeScope,
    alive: Rc<Cell<bool>>,
    name: &'static str,
}
struct Lease(Rc<Cell<bool>>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.set(false);
    }
}
impl Owner {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        name: &'static str,
    ) -> gfx_ui::errors::Result<Self> {
        ctx.validate_widget_owner(root)?;
        let alive = Rc::new(Cell::new(true));
        let lease = Lease(alive.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(Self {
            id: root.id(),
            scope: ctx.tree.scope().clone(),
            alive,
            name,
        })
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.scope == *ctx.tree.scope(),
            "{} belongs to another window",
            self.name
        );
        anyhow::ensure!(
            self.alive.get() && ctx.tree.has_node(self.id),
            "{} has retired",
            self.name
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

    #[test]
    fn foreign_widget_cannot_create_a_local_owner_lease_with_a_reused_id() {
        with_build_context(|ctx| {
            let local = Rect::build(ctx).unwrap();
            with_build_context(|other| {
                let foreign = Rect::build(other).unwrap();
                assert_eq!(local.id(), foreign.id());
                let result = Owner::new(ctx, foreign.as_ref(), "test context");
                assert!(
                    result.is_err(),
                    "a foreign widget acquired a local lifetime lease"
                );
            });
            let accepted = Owner::new(ctx, local.as_ref(), "test context").unwrap();
            accepted.validate(ctx).unwrap();
        });
    }
}
