//! Native Accordion parts and transactional values from the pinned Base UI primitive.
mod content;
mod index;
mod item;
mod item_model;
mod model;
mod root_direction;
mod state;
mod trigger;
pub use content::{
    AccordionContent, AccordionContentContext, AccordionContentProps, AccordionContentStatus,
};
use gfx_ui::{
    build::BuildContext, elements::DynChildren, layout::StyleExt, macros::component, prelude::*,
};
pub use item::{AccordionItem, AccordionItemProps};
pub use item_model::{
    AccordionItemContext, AccordionItemEvents, AccordionItemSnapshot, AccordionItemState,
    AccordionOpenChangeHandler, AccordionTransitionStatus,
};
pub use model::AccordionContext;
use model::Model;
pub use state::{
    AccordionChangeEvent, AccordionChangeHandler, AccordionChangeReason, AccordionEvents,
    AccordionOrientation, AccordionState,
};
pub use trigger::{AccordionTrigger, AccordionTriggerProps};

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Accordion {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    model: Option<Model>,
}
impl Accordion {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let model = Model::new(ctx, self.root.as_mut())?;
        self.model = Some(model);
        // The source Root is one plain flex node. An extra decorated host changes containing
        // blocks and direct-child semantics; use the retained dynamic root itself.
        self.root.width(pct(100.0)).flex_direction(flex_column());
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> AccordionContext {
        self.model
            .as_ref()
            .expect("initialized Accordion")
            .context()
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        state: &AccordionState,
        events: AccordionEvents,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_widget_owner(self.root.as_ref())?;
        self.context().validate(ctx)?;
        self.model.as_ref().unwrap().prepare(ctx)?;
        self.model
            .as_ref()
            .expect("initialized Accordion")
            .configure(state, events);
        Ok(())
    }
}
