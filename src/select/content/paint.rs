//! Source CSS animations: enter slides/fades/zooms; exit only fades/zooms about the retained origin.
use crate::anchored::{Placement, Side};
use gfx_ui::lib::peniko::kurbo::Affine;
pub(super) struct Paint {
    pub placement: Placement,
    pub owner: (f64, f64),
    pub scale: f64,
    pub progress: f32,
    pub align_item: bool,
    pub entering: bool,
}
pub(super) fn matrix(i: Paint) -> Affine {
    let p = i.placement;
    let remaining = f64::from(1. - i.progress);
    let (dx, dy) = if i.align_item || !i.entering {
        (0., 0.)
    } else {
        match p.side {
            Side::Top => (0., 8.),
            Side::Bottom => (0., -8.),
            Side::Left | Side::InlineStart => (8., 0.),
            _ => (-8., 0.),
        }
    };
    let zoom = if i.align_item {
        1.
    } else {
        0.95 + 0.05 * f64::from(i.progress)
    };
    let x = (p.x * i.scale + 0.5).floor() / i.scale;
    let y = (p.y * i.scale + 0.5).floor() / i.scale;
    Affine::translate((
        x - i.owner.0 + dx * remaining,
        y - i.owner.1 + dy * remaining,
    )) * Affine::translate(p.origin)
        * Affine::scale(zoom)
        * Affine::translate((-p.origin.0, -p.origin.1))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::anchored::Align;
    use gfx_ui::lib::peniko::kurbo::Point;
    #[test]
    fn both_animation_phases_match_actual_official_easing_opacity_and_transformed_boxes() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/select-motion-browser.json"
        ))
        .unwrap();
        for c in cases.as_array().unwrap() {
            assert_eq!(c["duration"], 100);
            assert_eq!(c["easing"], "ease");
            let rect = &c["positioner"];
            let placement = Placement {
                x: rect["x"].as_f64().unwrap(),
                y: rect["y"].as_f64().unwrap(),
                side: Side::Bottom,
                align: Align::Center,
                anchor_hidden: false,
                origin: (
                    c["origin"][0].as_f64().unwrap(),
                    c["origin"][1].as_f64().unwrap(),
                ),
            };
            for s in c["samples"].as_array().unwrap() {
                let curve = crate::motion::css_ease(s["time"].as_f64().unwrap() as f32);
                let entering = c["phase"] == "enter";
                let progress = if entering { curve } else { 1. - curve };
                assert!(
                    (f64::from(progress) - s["opacity"].as_f64().unwrap()).abs() < 0.00001,
                    "{c}"
                );
                let m = matrix(Paint {
                    placement,
                    owner: (0., 0.),
                    scale: 1.,
                    progress,
                    align_item: false,
                    entering,
                });
                let a = m * Point::new(0., 0.);
                let b = m * Point::new(
                    rect["width"].as_f64().unwrap(),
                    rect["height"].as_f64().unwrap(),
                );
                for (actual, key) in [
                    (a.x, "x"),
                    (a.y, "y"),
                    (b.x - a.x, "width"),
                    (b.y - a.y, "height"),
                ] {
                    assert!(
                        (actual - s["box"][key].as_f64().unwrap()).abs() < 0.0001,
                        "{} {} {} {key}: {actual} != {}",
                        c["style"],
                        c["phase"],
                        s["time"],
                        s["box"][key]
                    );
                }
            }
        }
    }
}
