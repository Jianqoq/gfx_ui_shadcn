//! A weak source provider; image effects publish status, not an aggregate of image children.
use super::ImageLoadingStatus;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::{Dependency, StateCell},
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};
pub(super) struct Root {
    pub status: StateCell<ImageLoadingStatus>,
    pub alive: Cell<bool>,
    window: LayoutTreeScope,
    pub id: ElementId,
}
#[derive(Clone)]
pub struct AvatarContext(pub(super) Weak<Root>);
// Window teardown drops callbacks without invoking them; the lease covers both paths.
struct RootLease(Rc<Root>);
impl Drop for RootLease {
    fn drop(&mut self) {
        self.0.alive.set(false);
        self.0.status.set_if_changed(ImageLoadingStatus::Idle);
    }
}
pub(super) fn root(
    ctx: &mut BuildContext,
    owner: &impl Widget,
) -> gfx_ui::errors::Result<Rc<Root>> {
    let root = Rc::new(Root {
        status: StateCell::new(ImageLoadingStatus::Idle),
        alive: Cell::new(true),
        window: ctx.tree.scope().clone(),
        id: owner.id(),
    });
    let lease = RootLease(root.clone());
    ctx.on_unmount(owner.id(), move |_| {
        drop(lease);
        Ok(())
    })?;
    Ok(root)
}
impl AvatarContext {
    pub(super) fn root(&self) -> anyhow::Result<Rc<Root>> {
        self.0
            .upgrade()
            .filter(|r| r.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Avatar root has retired"))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let root = self.root()?;
        anyhow::ensure!(
            root.window == *ctx.tree.scope(),
            "Avatar context belongs to another window"
        );
        anyhow::ensure!(ctx.tree.has_node(root.id), "Avatar root has retired");
        Ok(())
    }
    pub(super) fn same(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
    pub fn loading_status(&self) -> anyhow::Result<ImageLoadingStatus> {
        Ok(self.root()?.status.get_val())
    }
    /// Bind a native derived reading without acquiring a writable provider state.
    pub fn status_dependency(&self) -> anyhow::Result<Dependency> {
        Ok(self.root()?.status.dependency())
    }
    pub(super) fn publish(&self, status: ImageLoadingStatus) {
        if let Ok(root) = self.root() {
            root.status.set_if_changed(status);
        }
    }
}
