//! The source's shadow-xs interpolates geometry as well as its premultiplied color.
use crate::{
    bindings::Bindings,
    motion,
    style::{Style, Variant},
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color, build::BuildContext, elements::Rect, ids::ElementId, props::RectShadow,
    var::StateCell,
};
fn presence(style: Style, variant: Variant) -> f32 {
    if style == Style::Vega && variant == Variant::Outline {
        1.0
    } else {
        0.0
    }
}
fn sample(progress: f32) -> (RectShadow, Color) {
    let progress = progress.clamp(0.0, 1.0);
    let mut color = alpha(Color::BLACK, 0.05);
    // CSS interpolates the already-resolved endpoint color, not a newly quantized alpha recipe.
    color.a = (f32::from(color.a) * progress).round() as u8;
    // Outer mode supports a real hard shadow at sigma zero. Explicitly disable a fully
    // transparent sample so absent shadows do not expand the disabled surface's opacity path.
    let strength = if color.a == 0 { 0.0 } else { 1.0 };
    (
        RectShadow::new(0.0, progress, progress)
            .outer()
            .strength(strength),
        color,
    )
}
pub(super) fn bind(
    ctx: &mut BuildContext,
    id: ElementId,
    scope: &Bindings,
    surface: &mut Rect,
    theme: &Theme,
    variant: &StateCell<Variant>,
) {
    let style = theme.style.clone();
    let variant = variant.clone();
    let target = scope.cell([style.dependency(), variant.dependency()], move || {
        presence(style.get_val(), variant.get_val())
    });
    let progress = motion::bind(ctx, id, scope, target.as_state(), &theme.motion);
    let p = progress.clone();
    let geometry = scope.cell([p.dependency()], move || sample(p.get_val()).0);
    let brush = scope.value([progress.dependency()], move || {
        Brush::Solid(sample(progress.get_val()).1)
    });
    // Surface's opacity layer includes its current shadow bounds, fading body and shadow together.
    surface.shadow(&geometry, brush);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shadow_presence_matches_the_official_computed_variant_matrix() {
        for (style, source) in [
            (
                Style::Nova,
                include_str!("../../docs/screenshots/browser-button-shadows-nova.json"),
            ),
            (
                Style::Vega,
                include_str!("../../docs/screenshots/browser-button-shadows-vega.json"),
            ),
        ] {
            let source: serde_json::Value = serde_json::from_str(source).unwrap();
            for node in source["nodes"].as_array().unwrap() {
                let id = node["id"].as_str().unwrap();
                let Some(name) = id
                    .strip_prefix("light-")
                    .or_else(|| id.strip_prefix("dark-"))
                else {
                    continue;
                };
                let variant = if name.starts_with("default-") {
                    Variant::Default
                } else if name.starts_with("outline-") {
                    Variant::Outline
                } else if name.starts_with("secondary-") {
                    Variant::Secondary
                } else if name.starts_with("ghost-") {
                    Variant::Ghost
                } else if name.starts_with("destructive-") {
                    Variant::Destructive
                } else if name.starts_with("link-") {
                    Variant::Link
                } else {
                    continue;
                };
                assert_eq!(
                    presence(style, variant) > 0.0,
                    node["shadow"].as_str().unwrap().contains("0.05"),
                    "{id}"
                );
            }
        }
    }
    #[test]
    fn transparent_shadow_does_not_expand_a_disabled_surface_opacity_group() {
        for progress in [0.0, 0.01, 0.02] {
            let (shadow, color) = sample(progress);
            assert_eq!(color.a, 0);
            assert_eq!(shadow.strength, 0.0);
        }
        let (shadow, color) = sample(1.0);
        assert_eq!(color.a, 13);
        assert_eq!(shadow.strength, 1.0);
    }
    #[test]
    fn sampled_geometry_and_color_match_real_browser_transition_frames() {
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../docs/screenshots/browser-button-shadows-vega.json"
        ))
        .unwrap();
        let frames = source["transition"].as_array().unwrap();
        assert_eq!(frames.len(), 5);
        for frame in frames {
            let time = frame["time"].as_f64().unwrap() as f32;
            let (geometry, color) = sample(motion::standard(time / 150.0));
            let last = frame["shadow"]
                .as_str()
                .unwrap()
                .rsplit(", ")
                .next()
                .unwrap();
            let fields = last.split_whitespace().collect::<Vec<_>>();
            // The final rgba alpha precedes four computed CSS length values.
            let alpha = fields[0].trim_end_matches(')').parse::<f32>().unwrap();
            let offset = fields[2].trim_end_matches("px").parse::<f32>().unwrap();
            let blur = fields[3].trim_end_matches("px").parse::<f32>().unwrap();
            // Chrome serializes these 0..2px lengths to about six significant digits.
            assert!((geometry.offset_y - offset).abs() <= 0.000005, "{time}");
            assert!((2.0 * geometry.std_dev - blur).abs() <= 0.000005, "{time}");
            assert_eq!(color.a, (alpha * 255.0).round() as u8, "{time}");
        }
    }
}
