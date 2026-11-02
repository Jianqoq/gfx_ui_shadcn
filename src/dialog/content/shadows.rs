//! Exact installed popup shadow recipes, authored in CSS front-to-back order.
use crate::{
    dialog::Presentation,
    theme::{Tokens, alpha},
};
use gfx_ui::{
    Color,
    props::{RectShadow, RectShadowLayer},
};
pub(super) fn layers(presentation: Presentation, tokens: &Tokens) -> Vec<RectShadowLayer> {
    if presentation.is_sheet() {
        let color = Color::rgba(0, 0, 0, 0.1);
        vec![
            RectShadowLayer::new(RectShadow::new(0.0, 10.0, 7.5).outer().spread(-3.0), color),
            RectShadowLayer::new(RectShadow::new(0.0, 4.0, 3.0).outer().spread(-4.0), color),
        ]
    } else {
        vec![RectShadowLayer::new(
            RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0),
            alpha(tokens.foreground, 0.1),
        )]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Mode;
    use gfx_ui::Brush;
    #[test]
    fn sheet_keeps_both_independent_gaussian_layers_and_css_order_in_every_mode_and_edge() {
        for mode in [Mode::Light, Mode::Dark] {
            for side in [
                Presentation::Top,
                Presentation::Right,
                Presentation::Bottom,
                Presentation::Left,
            ] {
                let layers = layers(side, &Tokens::neutral(mode));
                assert_eq!(layers.len(), 2);
                assert_eq!(
                    layers[0].shadow,
                    RectShadow::new(0.0, 10.0, 7.5).outer().spread(-3.0)
                );
                assert_eq!(
                    layers[1].shadow,
                    RectShadow::new(0.0, 4.0, 3.0).outer().spread(-4.0)
                );
                for layer in layers {
                    assert_eq!(layer.color, Brush::Solid(Color::rgba(0, 0, 0, 0.1)));
                }
            }
        }
    }
    #[test]
    fn dialog_keeps_one_live_foreground_ring_and_preserves_custom_token_alpha() {
        let mut tokens = Tokens::neutral(Mode::Light);
        tokens.foreground = Color::rgba(120, 80, 30, 0.5);
        let layers = layers(Presentation::Dialog, &tokens);
        assert_eq!(layers.len(), 1);
        assert_eq!(
            layers[0].shadow,
            RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0)
        );
        assert_eq!(layers[0].color, Brush::Solid(alpha(tokens.foreground, 0.1)));
    }
}
