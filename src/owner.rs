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
struct Retirement<F: FnOnce()>(Option<F>);
impl<F: FnOnce()> Drop for Retirement<F> {
    fn drop(&mut self) {
        if let Some(retire) = self.0.take() {
            retire();
        }
    }
}
/// Native removal invokes cleanup callbacks, while whole-window destruction drops them.
/// Own the action in both paths, once, without retaining a BuildContext or borrowing widgets.
pub(crate) fn on_native_retire(
    ctx: &mut BuildContext,
    owner: &impl Widget,
    retire: impl FnOnce() + 'static,
) -> gfx_ui::errors::Result<()> {
    ctx.validate_widget_owner(owner)?;
    let retirement = Retirement(Some(retire));
    ctx.on_unmount(owner.id(), move |_| {
        drop(retirement);
        Ok(())
    })?;
    Ok(())
}
impl Owner {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        name: &'static str,
    ) -> gfx_ui::errors::Result<Self> {
        let alive = Rc::new(Cell::new(true));
        let retired = alive.clone();
        on_native_retire(ctx, root, move || retired.set(false))?;
        Ok(Self {
            id: root.id(),
            scope: ctx.tree.scope().clone(),
            alive,
            name,
        })
    }
    pub(super) fn id(&self) -> ElementId {
        self.id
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
    #[test]
    fn native_retirement_runs_once_on_removal_and_on_whole_window_destruction() {
        for remove in [false, true] {
            let calls = Rc::new(Cell::new(0));
            let observed = calls.clone();
            with_build_context(|ctx| {
                let owner = Rect::build(ctx).unwrap();
                let retired = observed.clone();
                on_native_retire(ctx, owner.as_ref(), move || retired.set(retired.get() + 1))
                    .unwrap();
                if remove {
                    ctx.remove(owner.id()).unwrap();
                    assert_eq!(observed.get(), 1);
                    let rejected = observed.clone();
                    assert!(
                        on_native_retire(ctx, owner.as_ref(), move || rejected.set(99)).is_err()
                    );
                } else {
                    assert_eq!(observed.get(), 0);
                }
            });
            assert_eq!(calls.get(), 1);
        }
    }
    #[test]
    fn native_retirement_rejects_reused_foreign_ids_before_registering_an_action() {
        let calls = Rc::new(Cell::new(0));
        with_build_context(|ctx| {
            let local = Rect::build(ctx).unwrap();
            with_build_context(|other| {
                let foreign = Rect::build(other).unwrap();
                assert_eq!(local.id(), foreign.id());
                let rejected = calls.clone();
                assert!(on_native_retire(ctx, foreign.as_ref(), move || rejected.set(99)).is_err());
                assert_eq!(calls.get(), 0);
            });
        });
        assert_eq!(calls.get(), 0);
    }
}
