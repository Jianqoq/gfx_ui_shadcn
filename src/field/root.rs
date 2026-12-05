//! Base Field.Root supplies a labelable scope around native controls and messages.
use super::labelable::{Member, Role};
use gfx_ui::{
    build::BuildContext,
    elements::{DynChildren, DynChildrenHandle},
    macros::component,
};

#[component(hierarchy:root, initialize:initialize)]
pub struct FieldRoot {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    scope: Option<Member>,
}

impl FieldRoot {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.scope = Some(Member::attach(ctx, self.root.as_ref(), Role::Scope, true)?);
        Ok(())
    }

    pub fn handle(&self) -> DynChildrenHandle {
        self.root.handle()
    }
}
