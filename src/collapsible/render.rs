//! Disclosure state on the caller's actual native Root.
use super::{CollapsibleContext, CollapsibleEvents, CollapsibleState, Model};
use crate::data::{Attributes, Provider};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    macros::component,
    var::State,
};

/// No additional layout node is introduced around the caller's widget.
#[component(hierarchy:root, initialize:initialize)]
pub struct CollapsibleRender<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: W,
    #[default(None)]
    model: Option<Model>,
    #[default(None)]
    attributes: Option<Provider>,
}

impl<W: Widget + StyleExt + 'static> CollapsibleRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        self.attributes = Some(Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }

    pub fn context(&self) -> CollapsibleContext {
        self.model.as_ref().unwrap().context()
    }

    /// Author declarations take precedence over the generated data attributes.
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        state: &CollapsibleState,
        events: CollapsibleEvents,
        attributes: Option<&State<Attributes>>,
    ) -> gfx_ui::errors::Result<()> {
        let model = self.context().validate(ctx)?;
        let empty = State::new(Attributes::default());
        self.attributes
            .as_ref()
            .unwrap()
            .bind(ctx, attributes.unwrap_or(&empty))?;
        model.configure(state, events);
        Ok(())
    }
}
