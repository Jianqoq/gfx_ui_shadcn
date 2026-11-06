use super::{ChartConfig, ChartPlot, ChartStyle};
use crate::{
    data::{Attributes, Provider},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::taffy::{Display, Position},
    macros::component,
    prelude::*,
    var::State,
};

/// The native aspect-video container. Supply any native plot widget as its content.
#[component(hierarchy:root {content},initialize:initialize)]
pub struct ChartContainer<W: Widget + StyleExt + 'static = ChartPlot> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    data: Option<Provider>,
}

impl<W: Widget + StyleExt + 'static> ChartContainer<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .display(Display::Block)
            .position(Position::Relative)
            .width(pct(100.0))
            .min_width(px(0.0))
            .aspect_ratio(Some(16.0 / 9.0));
        self.content
            .position(Position::Absolute)
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0));
        let data = Provider::new(ctx, self.root.as_ref())?;
        data.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "chart")),
        )?;
        self.data = Some(data);
        Ok(())
    }

    /// Resolve and validate the authored colors and icons for this chart and its parts.
    pub fn configure(
        &mut self,
        theme: &Theme,
        config: ChartConfig,
    ) -> gfx_ui::errors::Result<ChartStyle> {
        ChartStyle::new(theme, config)
    }
}
