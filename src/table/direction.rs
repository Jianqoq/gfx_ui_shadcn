//! The scroll container and the document table resolve their own inline direction.
use super::parts::TableGridSurface;
use crate::{
    bindings::Bindings,
    layout_direction::{
        LayoutDirection, LayoutDirectionReading, paragraph_direction, use_layout_direction,
    },
    scoped,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    text::TextStyle,
    var::VarCellArg,
};

pub(super) struct Flow {
    _viewport: LayoutDirectionReading,
    grid: LayoutDirectionReading,
    declaration: Option<scoped::Provider<Option<LayoutDirection>>>,
    source: Bindings,
    _styles: Bindings,
}

impl Flow {
    pub fn install(
        ctx: &mut BuildContext,
        surface: &mut TableGridSurface,
    ) -> gfx_ui::errors::Result<Self> {
        let viewport_reading = use_layout_direction(ctx, surface.root.as_ref())?;
        let viewport_flow = viewport_reading.source();
        let grid = surface.content.as_mut();
        let reading = use_layout_direction(ctx, grid)?;
        let styles = Bindings::default();
        styles.attach(ctx, surface.root.id())?;
        let direction = styles.cell([viewport_flow.dependency()], move || {
            viewport_flow.get_val().unwrap_or_default()
        });
        surface.root.layout_direction(&direction);
        surface.body.layout_direction(&direction);
        surface.bottom.layout_direction(&direction);
        // The inner scrollport is the flex parent of the oversized scroll plane.
        // It must place inline-start at the right edge for an inherited RTL viewport.
        surface.viewport.layout_direction(&direction);
        let flow = reading.source();
        let layout = flow.clone();
        grid.layout_direction(&styles.cell([layout.dependency()], move || {
            layout.get_val().unwrap_or_default()
        }));
        ctx.provide_default_text_style(
            grid.id(),
            styles.value([flow.dependency()], move || TextStyle {
                direction: flow.get_val().map(paragraph_direction),
                ..Default::default()
            }),
        )?;
        let source = Bindings::default();
        source.attach(ctx, grid.id())?;
        Ok(Self {
            _viewport: viewport_reading,
            grid: reading,
            declaration: None,
            source,
            _styles: styles,
        })
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.grid.prepare(ctx)
    }

    pub fn declare(
        &mut self,
        ctx: &mut BuildContext,
        owner: &impl Widget,
        direction: Option<VarCellArg<'_, LayoutDirection>>,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_widget_owner(owner)?;
        let Some(direction) = direction else {
            self.source.clear();
            self.declaration = None;
            return self.prepare(ctx);
        };
        if self.declaration.is_none() {
            self.declaration = Some(scoped::Provider::new(ctx, owner)?);
        }
        let provider = self.declaration.as_ref().unwrap();
        provider.validate(ctx)?;
        self.source.clear();
        let value = provider.value();
        match direction {
            VarCellArg::Value(direction) => value.set_if_changed(Some(direction)),
            VarCellArg::State(direction) => self.source.watch(direction, move |direction| {
                value.set_if_changed(Some(direction))
            }),
        }
        self.prepare(ctx)
    }
}
