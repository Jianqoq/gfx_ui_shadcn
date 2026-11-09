//! Shared physical boundary for actual source Portals, never generic render-only portals.
use crate::{data, fieldset, scoped};
use gfx_ui::build::{BuildContext, Widget};
pub(crate) struct Boundary {
    _source: data::source::Portal,
    native_disabled: scoped::Provider<fieldset::Disabled>,
}
impl Boundary {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        surface: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        // Source selectors/CSS stop here; React contexts deliberately remain logical.
        let source = data::source::Portal::new(ctx, owner, surface)?;
        let native_disabled = scoped::Provider::new(ctx, surface)?;
        ctx.set_text_style_inheritance(surface, gfx_ui::text::TextStyleInheritance::Window)?;
        ctx.set_window_layout_root(surface, true)?;
        Ok(Self {
            _source: source,
            native_disabled,
        })
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.native_disabled.prepare(ctx)
    }
}
