//! Base UI's non-visual direction context. It never sets document/text layout direction.
mod context;
mod scope;
use crate::bindings::Bindings;
use context::Provider;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    var::StateCell,
};
pub use scope::{DirectionScope, DirectionTarget};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

/// An alias of its actual child root: no additional layout, paint, hit or semantic node.
/// An omitted direction resets this scope to LTR, including inside an RTL provider.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct DirectionProvider<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    provider: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> DirectionProvider<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.provider = Some(Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.provider.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        direction: Option<&StateCell<Direction>>,
    ) -> gfx_ui::errors::Result<()> {
        let provider = self.provider.as_ref().unwrap();
        provider.validate(ctx)?;
        self.bindings.clear();
        let output = provider.value();
        if let Some(source) = direction {
            self.bindings
                .watch(source, move |value| output.set_if_changed(value));
        } else {
            output.set_if_changed(Direction::Ltr);
        }
        provider.prepare(ctx)
    }
}

/// Owner-scoped hook for native component authors. Keep it with the widget, call `prepare` before
/// layout, and bind `source()` to behavior. Logical ancestors, including across portals, supply
/// context; physical painting layers, CSS-like layout directions and sibling providers do not.
pub struct DirectionReading(context::Reading);
impl DirectionReading {
    /// Observe or bind this context-owned output; publish direction through the provider input.
    pub fn source(&self) -> StateCell<Direction> {
        self.0.value()
    }
    pub(crate) fn read_source(&self, ctx: &BuildContext) -> anyhow::Result<StateCell<Direction>> {
        self.0.read_source(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.prepare(ctx)
    }
}
pub fn use_direction(
    ctx: &mut BuildContext,
    owner: &impl Widget,
) -> gfx_ui::errors::Result<DirectionReading> {
    Ok(DirectionReading(context::Reading::new(ctx, owner)?))
}
