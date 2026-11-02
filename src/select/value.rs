use super::SelectContext;
use crate::{bindings::Bindings, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Text,
    macros::component,
    text::{TextOverflow, TextWrap},
};
#[component(hierarchy:root,initialize:initialize)]
pub struct SelectValue {
    #[child]
    pub root: Text,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl SelectValue {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Value")?);
        self.bindings.attach(ctx, self.id())?;
        Ok(())
    }
    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        context: &SelectContext<T>,
        placeholder: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        let view = model.view();
        let placeholder = placeholder.to_owned();
        let text = self.bindings.value(
            [view.text.dependency(), view.empty.dependency()],
            move || {
                if view.empty.get_val() {
                    placeholder.clone()
                } else {
                    view.text.get_ref().clone()
                }
            },
        );
        self.root.text(&text).overflow(TextOverflow::Clip);
        self.root.wrap(TextWrap::None);
        Ok(())
    }
}
