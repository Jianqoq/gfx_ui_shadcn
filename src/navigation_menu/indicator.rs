//! Pinned indicator chrome: one rounded corner, clipped relative placement, and shadow-md.
#[cfg(test)]
mod tests;

use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    macros::component,
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
};

#[component(hierarchy:root {arrow}, initialize:initialize)]
pub struct NavigationMenuIndicator {
    #[child]
    pub root: Rect,
    #[child]
    #[view_transform]
    arrow: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl NavigationMenuIndicator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.root
            .color(Color::TRANSPARENT)
            .height(px(6.))
            .flex_direction(flex_row())
            .justify_content(justify_center())
            .align_items(align_end())
            .overflow_x(gfx_ui::lib::taffy::Overflow::Clip)
            .overflow_y(gfx_ui::lib::taffy::Overflow::Clip)
            .clip_children(true);
        self.root.semantics_handle().set_excluded(true);
        self.arrow
            .width(px(8.))
            .height(px(8.))
            .flex_shrink(0.)
            // Relative layout resolves the percentage against the actual containing height.
            // Keeping this in Taffy avoids stale default-height transforms and post-layout hooks.
            .position(relative())
            .inset_top(pct(60.))
            .translate(Affine::rotate_about(std::f64::consts::FRAC_PI_4, (4., 4.)))
            .shadows(vec![
                RectShadowLayer::new(
                    RectShadow::new(0., 4., 3.)
                        .outer()
                        .spread(-1.)
                        .strength(0.1),
                    Color::BLACK,
                ),
                RectShadowLayer::new(
                    RectShadow::new(0., 2., 2.)
                        .outer()
                        .spread(-2.)
                        .strength(0.1),
                    Color::BLACK,
                ),
            ]);
        Ok(())
    }

    pub fn configure(&mut self, theme: &Theme) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.arrow
            .color(self.bindings.value([tokens.dependency()], move || {
                gfx_ui::Brush::Solid(tokens.get_val().border)
            }));
        // rounded-tl-sm targets one corner; the pinned theme's small radius is 0.6*--radius.
        // Rounding every corner to a fixed 2px made the rotated tip visibly too tall.
        let tokens = theme.tokens.clone();
        self.arrow
            .border_radius(&self.bindings.cell([tokens.dependency()], move || {
                BorderRadius::top_left(tokens.get_val().radius * 0.6)
            }));
    }
}
