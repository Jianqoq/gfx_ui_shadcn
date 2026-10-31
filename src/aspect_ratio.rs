//! Responsive ratio container. Its real dynamic layout root preserves arbitrary caller content.
use gfx_ui::{
    build::BuildContext, elements::DynChildren, layout::StyleExt, macros::component, prelude::*,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct AspectRatio {
    #[child]
    pub root: DynChildren,
}
impl AspectRatio {
    fn initialize(&mut self, _ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // Leave width auto: an explicit height must also be able to determine the width.
        self.root.flex_direction(flex_column());
        Ok(())
    }
    /// Configure a finite positive width/height ratio without remounting or clipping children.
    /// Invalid replacements leave the previous layout and child identities intact.
    pub fn configure(&mut self, ratio: f32) -> gfx_ui::errors::Result<()> {
        if !ratio.is_finite() || ratio <= 0.0 {
            return Err(anyhow::anyhow!("AspectRatio requires a finite positive ratio").into());
        }
        self.root.aspect_ratio(Some(ratio));
        Ok(())
    }
}
