use super::{AlertContext, structure::ACTION_SLOT};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    style::Style,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::component,
    prelude::*,
    var::State,
};
/// Arbitrary retained controls with physical top and right insets.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AlertAction {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    attributes: Option<Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl AlertAction {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let attributes = Provider::new(ctx, self.root.as_ref())?;
        attributes.bind(
            ctx,
            &State::new(Attributes::default().with("slot", ACTION_SLOT)),
        )?;
        self.attributes = Some(attributes);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        scope: &AlertContext,
    ) -> gfx_ui::errors::Result<()> {
        self.attributes.as_ref().unwrap().validate(ctx)?;
        scope.validate(ctx)?;
        let Some(owner) = scope.owner() else {
            return Err(anyhow::anyhow!("AlertAction requires its Alert context").into());
        };
        // Queued factories configure before attachment. Validate known ancestry, but let the
        // candidate transaction attach a detached root. Layout discovers the actual slot marker.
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
        let direction = self.direction.as_ref().unwrap().source();
        self.root
            .layout_direction(&self.bindings.cell([direction.dependency()], move || {
                direction.get_val().unwrap_or_default()
            }));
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
