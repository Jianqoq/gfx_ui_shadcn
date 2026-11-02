//! Native Base Tabs: independent composable parts, typed values and window-owned focus/selection.
mod content;
mod list;
mod model;
mod state;
mod trigger;
use crate::bindings::Bindings;
pub use content::{TabsContent, TabsContentProps};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    prelude::*,
};
pub use list::{TabsList, TabsListContext, TabsListRecipe, tabs_list_variants};
pub use model::TabsContext;
pub use state::{
    TabsActivationDirection, TabsChangeEvent, TabsChangeHandler, TabsChangeReason, TabsEvents,
    TabsListState, TabsOrientation, TabsState, TabsVariant,
};
pub use trigger::{TabsTrigger, TabsTriggerProps};
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Tabs<T: Clone + PartialEq + 'static = usize> {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    model: Option<model::Model<T>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<T: Clone + PartialEq + 'static> Tabs<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.model = Some(model::Model::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    pub fn context(&self) -> TabsContext<T> {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        state: &TabsState<T>,
        events: TabsEvents<T>,
    ) -> gfx_ui::errors::Result<()> {
        self.model.as_ref().unwrap().configure(ctx, state, events)?;
        self.bindings.clear();
        let orientation = state.orientation.clone();
        self.root.gap(px(8.0)).flex_direction(&self.bindings.cell(
            [orientation.dependency()],
            move || {
                if orientation.get_val() == TabsOrientation::Horizontal {
                    flex_column()
                } else {
                    flex_row()
                }
            },
        ));
        Ok(())
    }
}
