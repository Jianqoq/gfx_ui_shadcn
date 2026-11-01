//! Native image surface helper for the source Card's direct img:first/last-child selectors.
use super::context::{Kind, Part};
use crate::theme::Theme;
use gfx_ui::{build::BuildContext, elements::Rect, macros::component, props::BorderRadius};
/// A real image-painted Rect, with caller-owned image Brush, dimensions and alternative text.
/// This helper adds no layout wrapper and is not one of the seven source Card exports.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct CardImage {
    #[child]
    pub root: Rect,
    #[default(None)]
    part: Option<Part>,
}
impl CardImage {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Image)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        let f = part.facts();
        let t = theme.tokens.clone();
        self.root.border_radius(
            &part
                .bindings
                .cell([f.dependency(), t.dependency()], move || {
                    let f = f.get_val();
                    let r = t.get_val().radius * 1.4;
                    BorderRadius {
                        top_left: if f.image_first { r } else { 0.0 },
                        top_right: if f.image_first { r } else { 0.0 },
                        bottom_left: if f.image_last { r } else { 0.0 },
                        bottom_right: if f.image_last { r } else { 0.0 },
                    }
                }),
        );
        Ok(())
    }
}
