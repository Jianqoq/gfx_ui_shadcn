//! Chromium's density-selected painted failure marker for the supported browser reference.
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::LengthPercentageAuto},
    macros::component,
    prelude::{absolute, px},
    text::TextAlignDirection,
    utils::brush::ImageBrush,
};

pub(super) const SIZE: f32 = 16.;
const NORMAL: &[u8; 14 * 16 * 4] = include_bytes!("../../../assets/chromium-broken-image-100.rgba");
const HIGH: &[u8; 28 * 32 * 4] = include_bytes!("../../../assets/chromium-broken-image-200.rgba");

thread_local! {
    static NORMAL_BRUSH: ImageBrush =
        ImageBrush::from_rgba8(14, 16, NORMAL.to_vec()).expect("embedded 1x failure marker");
    static HIGH_BRUSH: ImageBrush =
        ImageBrush::from_rgba8(28, 32, HIGH.to_vec()).expect("embedded 2x failure marker");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Density {
    Normal,
    High,
}

impl Density {
    fn at_scale(scale: f32) -> Self {
        if scale >= 2. {
            Self::High
        } else {
            Self::Normal
        }
    }

    fn brush(self) -> (u32, u32, ImageBrush) {
        match self {
            Self::Normal => (14, 16, NORMAL_BRUSH.with(Clone::clone)),
            Self::High => (28, 32, HIGH_BRUSH.with(Clone::clone)),
        }
    }
}

#[component(hierarchy:root {pixels},initialize:initialize,prepare:prepare)]
pub(super) struct FailureMarker {
    #[child]
    root: Rect,
    #[child]
    #[view_transform]
    pixels: Rect,
    #[default(None)]
    density: Option<Density>,
}

impl FailureMarker {
    pub(super) fn place(&mut self, inline: TextAlignDirection, offset: f32) {
        let start = LengthPercentageAuto::length(offset);
        let other = LengthPercentageAuto::auto();
        let (left, right) = if inline == TextAlignDirection::Ltr {
            (start, other)
        } else {
            (other, start)
        };
        self.root
            .position(absolute())
            .inset_left(left)
            .inset_right(right)
            .inset_top(px(offset));
    }

    fn initialize(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .width(px(SIZE))
            .height(px(SIZE))
            .flex_shrink(0.)
            .exclude_from_semantics();
        self.pixels
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .exclude_from_semantics();
        self.root.visible(false);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let selected = Density::at_scale(ctx.scale_factor());
        if self.root.is_visible() && self.density != Some(selected) {
            let (width, height, brush) = selected.brush();
            self.pixels
                .width(px(width as f32))
                .height(px(height as f32))
                .color(Brush::Image(brush))
                .translate(Affine::scale_non_uniform(
                    f64::from(SIZE) / f64::from(width),
                    f64::from(SIZE) / f64::from(height),
                ));
            self.density = Some(selected);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_density_threshold_keeps_one_cached_image_per_resolution() {
        for (scale, expected) in [
            (1., (14, 16)),
            (1.25, (14, 16)),
            (1.5, (14, 16)),
            (2., (28, 32)),
            (2.5, (28, 32)),
        ] {
            let density = Density::at_scale(scale);
            let (width, height, brush) = density.brush();
            assert_eq!((width, height), expected);
            assert_eq!(brush.dimensions().unwrap(), expected);
            assert_eq!(brush, density.brush().2);
        }
    }
}
