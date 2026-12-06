//! Retained default declarations for Field parts whose configuration does not take a context.
use crate::bindings::Bindings;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    text::{TextLineHeight, TextStyle},
    var::{Dependency, Derived},
};

pub(super) const SMALL_LEADING: TextLineHeight = TextLineHeight::Multiple(20.0 / 14.0);
pub(super) const SNUG_LEADING: TextLineHeight = TextLineHeight::Multiple(1.375);

#[derive(Default)]
pub(super) struct Typography(Derived<TextStyle>);

impl Typography {
    pub fn attach(&self, ctx: &mut BuildContext, owner: ElementId) -> gfx_ui::errors::Result<()> {
        ctx.provide_default_text_style(owner, self.0.as_state())?;
        Ok(())
    }

    pub fn bind(
        &self,
        bindings: &Bindings,
        inputs: impl IntoIterator<Item = Dependency>,
        style: impl Fn() -> TextStyle + 'static,
    ) {
        let recipe = bindings.value(inputs, style);
        let destination = self.0.clone();
        bindings.on_retire(move || destination.clear_bindings());
        self.0.bind_state(recipe.as_state(), Clone::clone);
    }
}
