//! Exact byte RGBA remains authoritative; HSV is only a reversible editing projection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hsva {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: u8,
}
impl Hsva {
    pub fn new(h: f64, s: f64, v: f64, a: u8) -> Option<Self> {
        (h.is_finite()
            && (0.0..=360.0).contains(&h)
            && s.is_finite()
            && (0.0..=1.0).contains(&s)
            && v.is_finite()
            && (0.0..=1.0).contains(&v))
        .then_some(Self { h, s, v, a })
    }
    pub fn from_rgba([r, g, b, a]: [u8; 4]) -> Self {
        let [r, g, b] = [r, g, b].map(|channel| f64::from(channel) / 255.0);
        let hi = r.max(g).max(b);
        let delta = hi - r.min(g).min(b);
        let h = if delta == 0.0 {
            0.0
        } else if hi == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if hi == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        Self {
            h,
            s: if hi == 0.0 { 0.0 } else { delta / hi },
            v: hi,
            a,
        }
    }
    pub fn rgba(self) -> [u8; 4] {
        let hue = self.h.rem_euclid(360.0) / 60.0;
        let chroma = self.v * self.s;
        let x = chroma * (1.0 - (hue.rem_euclid(2.0) - 1.0).abs());
        let [r, g, b] = match hue as u8 {
            0 => [chroma, x, 0.0],
            1 => [x, chroma, 0.0],
            2 => [0.0, chroma, x],
            3 => [0.0, x, chroma],
            4 => [x, 0.0, chroma],
            _ => [chroma, 0.0, x],
        };
        let base = self.v - chroma;
        let [r, g, b] = [r, g, b].map(|channel| ((channel + base) * 255.0).round() as u8);
        // Do not round-trip alpha through normalized f32: every loaded byte must survive.
        [r, g, b, self.a]
    }
}
pub(super) fn hex([r, g, b, a]: [u8; 4]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
}
pub(super) fn parse_hex(value: &str) -> Option<[u8; 4]> {
    let digits = value.trim().strip_prefix('#')?.as_bytes();
    if !matches!(digits.len(), 6 | 8) {
        return None;
    }
    let nibble = |digit| match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    };
    let mut rgba = [0, 0, 0, 255];
    for (channel, pair) in rgba.iter_mut().zip(digits.as_chunks::<2>().0) {
        *channel = (nibble(pair[0])? << 4) | nibble(pair[1])?;
    }
    Some(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hsv_primary_edges_and_midpoints_use_encoded_srgb_channels() {
        for (hue, rgb) in [
            (0., [255, 0, 0]),
            (60., [255, 255, 0]),
            (120., [0, 255, 0]),
            (180., [0, 255, 255]),
            (240., [0, 0, 255]),
            (300., [255, 0, 255]),
            (360., [255, 0, 0]),
        ] {
            assert_eq!(
                Hsva::new(hue, 1., 1., 17).unwrap().rgba(),
                [rgb[0], rgb[1], rgb[2], 17]
            );
        }
        assert_eq!(
            Hsva::new(0., 0.5, 0.5, 128).unwrap().rgba(),
            [128, 64, 64, 128]
        );
        for hue in [0., 137., 360.] {
            assert_eq!(
                Hsva::new(hue, 0., 1., 0).unwrap().rgba(),
                [255, 255, 255, 0]
            );
            assert_eq!(Hsva::new(hue, 1., 0., 255).unwrap().rgba(), [0, 0, 0, 255]);
        }
    }
    #[test]
    fn every_rgb_byte_tuple_roundtrips_without_losing_transparent_rgb_or_alpha() {
        for packed in 0..(1_u32 << 24) {
            let rgba = [
                (packed >> 16) as u8,
                (packed >> 8) as u8,
                packed as u8,
                (packed ^ (packed >> 8) ^ (packed >> 16)) as u8,
            ];
            assert_eq!(Hsva::from_rgba(rgba).rgba(), rgba);
        }
        for alpha in 0..=255 {
            let rgba = [1, 17, 255, alpha];
            assert_eq!(Hsva::from_rgba(rgba).rgba(), rgba);
        }
    }
    #[test]
    fn hsv_rejects_nonfinite_and_out_of_range_authored_values() {
        for h in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1., 361.] {
            assert!(Hsva::new(h, 0.5, 0.5, 255).is_none());
        }
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.01, 1.01] {
            assert!(Hsva::new(0., value, 0.5, 255).is_none());
            assert!(Hsva::new(0., 0.5, value, 255).is_none());
        }
    }
    #[test]
    fn hex_defaults_omitted_alpha_and_preserves_explicit_bytes() {
        assert_eq!(parse_hex("  #2a2e39\n"), Some([42, 46, 57, 255]));
        assert_eq!(parse_hex("  #0123aB00\n"), Some([1, 35, 171, 0]));
        assert_eq!(hex([1, 35, 171, 0]), "#0123AB00");
        for invalid in [
            "",
            "#FFF",
            "#12345",
            "#1234567",
            "2A2E39",
            "00112233",
            "#2A2E3G",
            "#0000000G",
            "#é000000",
            "rgba(1,2,3,1)",
            "hsl(0 0% 0%)",
            "#0011223344",
        ] {
            assert_eq!(parse_hex(invalid), None, "{invalid}");
        }
        for channel in 0..4 {
            for value in 0..=255 {
                let mut rgba = [1, 35, 171, 0];
                rgba[channel] = value;
                assert_eq!(parse_hex(&hex(rgba)), Some(rgba));
            }
        }
    }
}
