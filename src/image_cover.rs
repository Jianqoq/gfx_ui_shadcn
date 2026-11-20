//! Center a decoded image inside the destination's independently laid-out clip box.
use gfx_ui::lib::peniko::kurbo::Affine;

pub(crate) fn centered_cover((iw, ih): (u32, u32), (w, h): (f32, f32)) -> Affine {
    let scale = (f64::from(w) / f64::from(iw)).max(f64::from(h) / f64::from(ih));
    Affine::translate((
        (f64::from(w) - f64::from(iw) * scale) / 2.,
        (f64::from(h) - f64::from(ih) * scale) / 2.,
    )) * Affine::scale(scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::lib::peniko::kurbo::Point;

    #[test]
    fn centers_both_wide_and_tall_sources_and_preserves_their_ratio() {
        for (natural, first, last) in [
            ((120, 40), (-60., 0.), (120., 60.)),
            ((40, 120), (0., -60.), (60., 120.)),
            ((40, 40), (0., 0.), (60., 60.)),
        ] {
            let cover = centered_cover(natural, (60., 60.));
            assert_eq!(cover * Point::ORIGIN, Point::from(first));
            assert_eq!(
                cover * Point::new(f64::from(natural.0), f64::from(natural.1)),
                Point::from(last)
            );
        }
        assert_eq!(centered_cover((40, 120), (0., 0.)), Affine::scale(0.));
    }
}
