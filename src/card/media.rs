//! Native image surfaces follow the Card's direct first/last source element selectors.
use super::context::{Kind, Part};
use crate::{
    data::{Provider, SourceElement},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, RectPixelSnapGrid},
    layout::StyleExt,
    macros::component,
    props::BorderRadius,
};

/// The ordinary Rect-backed image helper. The caller supplies its image, size and semantics.
pub type CardImage = CardImageRender<Rect>;

/// Exposes the Rect painting the actual native image root.
pub trait CardImageSurface: Widget + StyleExt + 'static {
    fn card_image_surface_mut(&mut self) -> &mut Rect;
}

impl CardImageSurface for Rect {
    fn card_image_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl CardImageSurface for DynChildren {
    fn card_image_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

/// Applies the direct image corner recipe to a caller-owned native root.
#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub struct CardImageRender<W: CardImageSurface = Rect> {
    #[child]
    pub root: W,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    _source: Option<Provider>,
}

impl<W: CardImageSurface> CardImageRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let owner = self.root.id();
        if self.root.card_image_surface_mut().id() != owner {
            return Err(anyhow::anyhow!("Card image surface must be its native root").into());
        }
        let source = Provider::new(ctx, self.root.as_ref())?;
        source.set_source_element(Some(SourceElement::Image));
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Image)?);
        self._source = Some(source);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(&mut self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        let facts = part.facts();
        let tokens = theme.tokens.clone();
        self.root
            .card_image_surface_mut()
            // A replaced image fits its logical box, then snaps the image draw
            // to device pixels. The containing Card clips on the logical grid.
            .pixel_snap_grid(RectPixelSnapGrid::LayoutThenDevice)
            .border_radius(&part.bindings.cell(
                [facts.dependency(), tokens.dependency()],
                move || {
                    let f = facts.get_val();
                    let radius = tokens.get_val().radius * 1.4;
                    let top = if f.image_first { radius } else { 0.0 };
                    let bottom = if f.image_last { radius } else { 0.0 };
                    BorderRadius {
                        top_left: top,
                        top_right: top,
                        bottom_left: bottom,
                        bottom_right: bottom,
                    }
                },
            ));
        Ok(())
    }
}
