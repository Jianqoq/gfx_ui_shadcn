//! Native declarations corresponding to an authored inline layout direction.
use crate::{bindings::Bindings, scoped};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    var::{StateCell, VarCellArg},
};

pub use gfx_ui::lib::taffy::Direction as LayoutDirection;

type Declaration = Option<LayoutDirection>;

/// Publishes visual inline direction on the supplied root and to layout consumers below it.
/// The root retains its layout and semantic identity.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct LayoutDirectionProvider<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    provider: Option<scoped::Provider<Declaration>>,
    #[default(None)]
    reading: Option<LayoutDirectionReading>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl<W: Widget + StyleExt + 'static> LayoutDirectionProvider<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let provider = scoped::Provider::new(ctx, self.root.as_ref())?;
        provider.value().set(Some(LayoutDirection::Ltr));
        self.provider = Some(provider);
        self.reading = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.reading.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure<'a>(
        &mut self,
        ctx: &BuildContext,
        direction: impl Into<VarCellArg<'a, LayoutDirection>>,
    ) -> gfx_ui::errors::Result<()> {
        let provider = self.provider.as_ref().unwrap();
        provider.validate(ctx)?;
        self.bindings.clear();
        let output = provider.value();
        match direction.into() {
            VarCellArg::Value(value) => output.set_if_changed(Some(value)),
            VarCellArg::State(source) => {
                self.bindings
                    .watch(source, move |value| output.set_if_changed(Some(value)));
            }
        }
        let source = self.reading.as_ref().unwrap().source();
        let flow = self.bindings.cell([source.dependency()], move || {
            source.get_val().unwrap_or_default()
        });
        self.root.layout_direction(&flow);
        self.prepare(ctx)
    }
}

/// Owner-scoped layout reading. A missing declaration leaves the caller's normal defaults.
pub struct LayoutDirectionReading(scoped::Reading<Declaration>);

impl LayoutDirectionReading {
    /// Observe the nearest declaration. Publish changes through the provider input.
    pub fn source(&self) -> StateCell<Option<LayoutDirection>> {
        self.0.value()
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.prepare(ctx)
    }
}

pub fn use_layout_direction(
    ctx: &mut BuildContext,
    owner: &impl Widget,
) -> gfx_ui::errors::Result<LayoutDirectionReading> {
    Ok(LayoutDirectionReading(scoped::Reading::new_source(
        ctx, owner,
    )?))
}

/// Tailwind's rtl: variant also matches descendants of an explicit RTL declaration.
/// An inner LTR declaration resets layout while the outer direction can still match this selector.
pub(crate) fn use_rtl_variant(
    ctx: &mut BuildContext,
    owner: &impl Widget,
) -> gfx_ui::errors::Result<LayoutDirectionReading> {
    Ok(LayoutDirectionReading(
        scoped::Reading::new_source_matching(ctx, owner, |direction| {
            direction == Some(LayoutDirection::Rtl)
        })?,
    ))
}
