//! Installed shadow-sm is two independent CSS layers, including its negative spread.
use crate::{bindings::Bindings, motion, tabs::TabsVariant, theme::alpha};
use gfx_ui::{
    Color,
    animation::VisualTransition,
    build::BuildContext,
    elements::Rect,
    ids::ElementId,
    props::{RectShadow, RectShadowLayer},
    var::StateCell,
};
fn layers(progress: f32) -> Vec<RectShadowLayer> {
    let p = progress.clamp(0.0, 1.0);
    let mut color = alpha(Color::BLACK, 0.1);
    color.a = (f32::from(color.a) * p).round() as u8;
    if color.a == 0 {
        return Vec::new();
    }
    vec![
        RectShadowLayer::new(RectShadow::new(0.0, p, 1.5 * p).outer(), color),
        RectShadowLayer::new(RectShadow::new(0.0, p, p).outer().spread(-p), color),
    ]
}
pub(in crate::tabs) fn bind(
    ctx: &mut BuildContext,
    id: ElementId,
    scope: &Bindings,
    surface: &mut Rect,
    selected: &StateCell<bool>,
    variant: &StateCell<TabsVariant>,
    policy: &StateCell<VisualTransition>,
) {
    let selected = selected.clone();
    let variant = variant.clone();
    let target = scope.cell([selected.dependency(), variant.dependency()], move || {
        if selected.get_val() && variant.get_val() == TabsVariant::Default {
            1.0
        } else {
            0.0
        }
    });
    let progress = motion::bind(ctx, id, scope, target.as_state(), policy);
    surface.shadows(scope.value([progress.dependency()], move || layers(progress.get_val())));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_small_shadow_keeps_both_layers_without_expanding_an_absent_shadow() {
        let visible = layers(1.0);
        assert_eq!(visible.len(), 2);
        assert_eq!(visible[0].shadow, RectShadow::new(0.0, 1.0, 1.5).outer());
        assert_eq!(
            visible[1].shadow,
            RectShadow::new(0.0, 1.0, 1.0).outer().spread(-1.0)
        );
        assert_eq!(visible[0].color, alpha(Color::BLACK, 0.1).into());
        assert!(layers(0.0).is_empty());
        assert!(layers(0.001).is_empty());
    }
}
