use super::{AlertContext, context::ActionMembership};
use crate::{bindings::Bindings, style::Style};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::component,
    prelude::*,
};
/// Arbitrary retained controls, positioned at the Alert's top/end edge.
#[component(hierarchy:root,initialize:initialize)]
pub struct AlertAction {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(ActionMembership::default())]
    membership: ActionMembership,
}
impl AlertAction {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let membership = self.membership.clone();
        ctx.on_unmount(self.id(), move |_| {
            membership.clear();
            Ok(())
        })?;
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        scope: &AlertContext,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        scope.validate(ctx)?;
        let Some(owner) = scope.owner() else {
            return Err(anyhow::anyhow!("AlertAction requires its Alert context").into());
        };
        // Queued factories configure before attachment. Validate known ancestry, but let the
        // candidate transaction attach a detached root; actual removal retires membership.
        let mut parent = ctx.tree.parent(self.id())?;
        if parent.is_some() {
            while let Some(id) = parent {
                if id == owner {
                    break;
                }
                parent = ctx.tree.parent(id)?;
            }
            if parent.is_none() {
                return Err(anyhow::anyhow!("AlertAction belongs inside its Alert").into());
            }
        }
        self.bindings.clear();
        self.membership.join(scope, self.id());
        self.root
            .position(absolute())
            .width(Dimension::fit_content())
            .height(Dimension::fit_content())
            .flex_direction(flex_row());
        let style = scope.style();
        self.root
            .inset_top(&self.bindings.cell([style.dependency()], move || {
                LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                    8.0
                } else {
                    10.0
                })
            }));
        let style = scope.style();
        self.root
            .inset_right(&self.bindings.cell([style.dependency()], move || {
                LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                    8.0
                } else {
                    12.0
                })
            }));
        Ok(())
    }
}
