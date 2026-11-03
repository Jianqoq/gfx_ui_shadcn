use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::{SemanticOrientation, SemanticRole},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}
#[component(hierarchy:root,initialize:initialize)]
pub struct Separator {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Separator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, orientation: Orientation) {
        self.bindings.clear();
        let t = theme.tokens.clone();
        self.root
            .semantic_role(SemanticRole::Separator)
            .flex_shrink(0.0)
            .color(
                self.bindings
                    .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
            );
        match orientation {
            Orientation::Horizontal => {
                // Vertical configuration owns stretch; retire it when returning to horizontal.
                self.root
                    .align_self(None)
                    .height(px(1.0))
                    .width(pct(100.0))
                    .semantic_orientation(SemanticOrientation::Horizontal);
            }
            Orientation::Vertical => {
                self.root
                    .width(px(1.0))
                    .height(gfx_ui::lib::taffy::Dimension::auto())
                    .align_self(Some(gfx_ui::lib::taffy::AlignSelf::STRETCH))
                    .semantic_orientation(SemanticOrientation::Vertical);
            }
        }
    }
}
