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
    root.shadows(scope.value([style.dependency()], move || shadow_layers(style.get_val())));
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

fn shadow_layers(style: Style) -> Vec<RectShadowLayer> {
    if style != Style::Vega {
        return Vec::new();
    }
    // CSS shadow-sm contains two layers. CSS blur radius is twice the Gaussian sigma;
    // the second layer's negative spread is independent of its offset and blur.
    // Keep the authored float alpha in the shadow's strength. Encoding 0.1 in
    // Color's byte alpha first turns it into 26/255 before compositing.
    vec![
        RectShadowLayer::new(
            RectShadow::new(0., 1., 1.5).outer().strength(0.1),
            Color::BLACK,
        ),
        RectShadowLayer::new(
            RectShadow::new(0., 1., 1.)
                .outer()
                .spread(-1.)
                .strength(0.1),
            Color::BLACK,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_shadow_alpha_retains_the_authored_float_precision() {
        assert!(shadow_layers(Style::Nova).is_empty());
        let layers = shadow_layers(Style::Vega);
        assert_eq!(layers.len(), 2);
        for layer in layers {
            let Brush::Solid(color) = layer.color else {
                panic!("CSS shadow-sm uses solid black");
            };
            let actual = f32::from(color.a) / 255.0 * layer.shadow.strength;
            assert!(
                (actual - 0.1).abs() <= 1.0e-7,
                "authored CSS alpha 0.1 became {actual}"
            );
            assert_eq!((color.r, color.g, color.b), (0, 0, 0));
        }
    }
}
