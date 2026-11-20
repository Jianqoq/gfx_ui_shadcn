//! Shared paint for the pinned shadcn shimmer utility.
use crate::theme::{Mode, alpha, from_oklab, mix_oklch, oklab};
use gfx_ui::{
    Color,
    utils::gradient::{ColorStop, GradientStops},
};

pub(crate) fn stops(base: Color, mode: Mode) -> GradientStops {
    let highlight = if mode == Mode::Dark {
        let [l, a, b] = oklab(base);
        from_oklab(
            [(l + 0.4).clamp(0.8, 1.0), a, b],
            (f64::from(base.a) / 255.0 + 0.4).min(1.0),
        )
    } else {
        alpha(base, 0.2)
    };
    let mid = mix_oklch(highlight, base, 0.5);
    GradientStops {
        stops: [
            (0.0, base),
            (0.25, mid),
            (0.5, highlight),
            (0.75, mid),
            (1.0, base),
        ]
        .into_iter()
        .map(|(position, color)| ColorStop { position, color })
        .collect(),
    }
}

pub(crate) fn spread(zero_advance: f32) -> f32 {
    // CSS default is 3ch + 40px in the title owner's own font.
    40. + 3. * zero_advance
}

pub(crate) fn endpoints(width: f32, height: f32, phase: f32, spread: f32) -> ([f32; 2], [f32; 2]) {
    let [start, end] = pixel_endpoints(width, height, phase, spread);
    (
        [start[0] / width, start[1] / height],
        [end[0] / width, end[1] / height],
    )
}

pub(crate) fn pixel_endpoints(width: f32, height: f32, phase: f32, spread: f32) -> [[f32; 2]; 2] {
    // The center travels with background-position in a 200% + 2*spread image.
    let (sin, cos) = 20_f32.to_radians().sin_cos();
    let center = -spread + (width + 2. * spread) * phase;
    let dx = spread * cos;
    let dy = spread * sin;
    [
        [center - dx, height / 2. - dy],
        [center + dx, height / 2. + dy],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_and_image_position_stay_in_title_pixels_at_each_size() {
        let (width, height) = (166., 17.5);
        let spread = spread(27.1115 / 3.);
        for (phase, expected_center) in [(0., -spread), (0.5, 83.), (1., width + spread)] {
            let (start, end) = endpoints(width, height, phase, spread);
            let center = (start[0] + end[0]) * width / 2.;
            let vector = [(end[0] - start[0]) * width, (end[1] - start[1]) * height];
            assert!((center - expected_center).abs() < 0.0002);
            assert!((vector[0].hypot(vector[1]) - 2. * spread).abs() < 0.0002);
        }
    }
}
