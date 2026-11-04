//! Settled source paint: physical :active is distinct from focus and value-gesture ownership.
use super::*;
use gfx_ui::props::{RectShadow, RectShadowLayer};

pub(super) fn bind(
    root: &mut Rect,
    scope: &Bindings,
    theme: &Theme,
    hover: &StateCell<bool>,
    pressed: &StateCell<bool>,
    capture: &StateCell<pointer::HoverCapture>,
    ordinal: usize,
) {
    let tokens = theme.tokens.clone();
    let style = theme.style.clone();
    root.border_color(
        scope.value([tokens.dependency(), style.dependency()], move || {
            Brush::Solid(if style.get_val() == Style::Nova {
                tokens.get_val().ring
            } else {
                tokens.get_val().primary
            })
        }),
    );
    let style = theme.style.clone();
    root.shadows(scope.value([style.dependency()], move || {
        if style.get_val() != Style::Vega {
            return Vec::new();
        }
        // CSS shadow-sm contains two layers. CSS blur radius is twice the Gaussian sigma;
        // the second layer's negative spread is independent of its offset and blur.
        let color = crate::theme::alpha(Color::BLACK, 0.1);
        vec![
            RectShadowLayer::new(RectShadow::new(0., 1., 1.5).outer(), color),
            RectShadowLayer::new(RectShadow::new(0., 1., 1.).outer().spread(-1.), color),
        ]
    }));
    let hover = hover.clone();
    let pressed = pressed.clone();
    let style = theme.style.clone();
    let capture = capture.clone();
    let width = scope.cell(
        [
            hover.dependency(),
            pressed.dependency(),
            style.dependency(),
            capture.dependency(),
        ],
        move || {
            let hovered = hover.get_val()
                && match capture.get_val() {
                    pointer::HoverCapture::Free => true,
                    pointer::HoverCapture::Pressed(Some(index)) => index == ordinal,
                    _ => false,
                };
            match style.get_val() {
                Style::Nova if hovered || pressed.get_val() => 3.,
                Style::Vega if hovered => 4.,
                _ => 0.,
            }
        },
    );
    let tokens = theme.tokens.clone();
    root.ring(
        &width,
        scope.value([tokens.dependency()], move || {
            Brush::Solid(crate::theme::alpha(tokens.get_val().ring, 0.5))
        }),
    );
}
