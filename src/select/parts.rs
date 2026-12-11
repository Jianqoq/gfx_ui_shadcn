//! Group labels and separators retain real native structure and caller-owned children.
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::State,
};
mod group;
pub use group::{
    SelectGroup, SelectGroupContext, SelectGroupPartProps, SelectGroupWithRoot, SelectLabel,
    SelectLabelWithRoot,
};

#[component(hierarchy:root,initialize:initialize)]
pub struct SelectSeparator {
    #[child]
    pub root: Rect,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    _source: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl SelectSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let source = Provider::new(ctx, self.root.as_ref())?;
        source.bind(
            ctx,
            &State::new(
                Attributes::default()
                    .with("slot", "select-separator")
                    .with("orientation", "horizontal"),
            ),
        )?;
        self._source = Some(source);
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Separator")?);
        self.bindings.attach(ctx, self.id())?;
        Ok(())
    }
    pub fn configure(&mut self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        self.root
            .semantic_role(SemanticRole::Separator)
            .height(px(1.))
            .flex_shrink(0.)
            .margin_top(px(4.))
            .margin_bottom(px(4.))
            .margin_left(px(-4.))
            .margin_right(px(-4.));
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
        Ok(())
    }
}
