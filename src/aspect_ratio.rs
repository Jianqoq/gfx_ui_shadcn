//! The pinned relative block container preserves ordinary CSS intrinsic/content sizing.
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Display, Position},
    macros::component,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct AspectRatio<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
}
impl<W: Widget + StyleExt + 'static> AspectRatio<W> {
    fn initialize(&mut self, _ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .display(Display::Block)
            .position(Position::Relative);
        Ok(())
    }
    /// Set the preferred width/height ratio, preserving the actual root and caller-owned content.
    /// CSS treats zero/invalid ratios as automatic sizing instead of retaining an older ratio.
    pub fn configure(&mut self, ratio: f32) {
        self.root
            .aspect_ratio((ratio.is_finite() && ratio > 0.0).then_some(ratio));
    }
}
