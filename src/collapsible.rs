//! Native parts of the pinned, deliberately unstyled Base Collapsible.
mod attributes;
mod content;
pub use content::{
    CollapsibleContent, CollapsibleContentContext, CollapsibleContentDimensions,
    CollapsibleContentPresence, CollapsibleContentProps, CollapsibleContentRender,
    CollapsibleContentRenderProps, CollapsibleContentStatus, CollapsiblePanelKeyframes,
    CollapsiblePanelSurface,
};
mod model;
mod render;
mod state;
#[cfg(test)]
mod tests;
mod transition;
mod trigger;
use gfx_ui::{
    build::BuildContext, elements::DynChildren, layout::StyleExt, lib::taffy::Display,
    macros::component,
};
pub use model::CollapsibleContext;
use model::Model;
pub use render::CollapsibleRender;
pub use state::{
    CollapsibleChangeEvent, CollapsibleChangeHandler, CollapsibleChangeReason, CollapsibleEvents,
    CollapsibleSnapshot, CollapsibleState,
};
pub use trigger::{
    CollapsibleTrigger, CollapsibleTriggerProps, CollapsibleTriggerRender,
    CollapsibleTriggerRenderLink, CollapsibleTriggerRenderProps,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct Collapsible {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    model: Option<Model>,
}
impl Collapsible {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.display(Display::Block);
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn context(&self) -> CollapsibleContext {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        state: &CollapsibleState,
        events: CollapsibleEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.context().validate(ctx)?.configure(state, events);
        Ok(())
    }
}
