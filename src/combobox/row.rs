//! Optional authored row ownership for grid comboboxes.
use crate::scoped;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct RowOwner(pub ElementId);

/// A native row with caller-authored layout. Its descendants become grid cells.
#[component(hierarchy:root {body}, initialize:initialize)]
pub struct ComboboxRow<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub body: W,
    #[default(None)]
    scope: Option<scoped::Provider<Option<RowOwner>>>,
}
impl<W: Widget + StyleExt + 'static> ComboboxRow<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let scope = scoped::Provider::new(ctx, self.root.as_ref())?;
        scope.value().set(Some(RowOwner(self.id())));
        self.scope = Some(scope);
        self.root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .semantic_role(SemanticRole::Row);
        Ok(())
    }
}
