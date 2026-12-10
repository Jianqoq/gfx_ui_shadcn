//! Native declarations corresponding to an authored inline layout direction.
use crate::{bindings::Bindings, scoped};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    text::{TextDirection, TextStyle, TextStyleOverlay},
    var::{DerivedCell, StateCell, VarCellArg},
};

pub use gfx_ui::lib::taffy::Direction as LayoutDirection;

type Declaration = Option<LayoutDirection>;

pub(crate) fn paragraph_direction(direction: LayoutDirection) -> TextDirection {
    match direction {
        LayoutDirection::Ltr => TextDirection::Ltr,
        LayoutDirection::Rtl => TextDirection::Rtl,
    }
}

/// Publishes inline layout and paragraph direction on the supplied root and descendants.
/// The root retains its layout and semantic identity.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct LayoutDirectionProvider<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    provider: Option<scoped::Provider<Declaration>>,
    #[default(None)]
    reading: Option<LayoutDirectionReading>,
    #[default(None)]
    text: Option<TextStyleOverlay>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl<W: Widget + StyleExt + 'static> LayoutDirectionProvider<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let provider = scoped::Provider::new(ctx, self.root.as_ref())?;
        provider.value().set(Some(LayoutDirection::Ltr));
        self.provider = Some(provider);
        self.text = Some(ctx.text_style_overlay(self.root.as_ref())?);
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
        let flow = self.reading.as_ref().unwrap().flow(&self.bindings);
        self.root.layout_direction(&flow);
        self.text.as_ref().unwrap().set(
            ctx,
            self.bindings.value([flow.dependency()], move || TextStyle {
                direction: Some(paragraph_direction(flow.get_val())),
                ..Default::default()
            }),
        )?;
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

    pub(crate) fn flow(&self, bindings: &Bindings) -> DerivedCell<LayoutDirection> {
        let source = self.source();
        bindings.cell([source.dependency()], move || {
            source.get_val().unwrap_or_default()
        })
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

pub(crate) fn use_layout_direction_at(
    ctx: &mut BuildContext,
    host: &impl Widget,
    id: ElementId,
) -> gfx_ui::errors::Result<LayoutDirectionReading> {
    Ok(LayoutDirectionReading(scoped::Reading::new_source_at(
        ctx, host, id,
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
