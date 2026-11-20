use crate::scroll_fade::{REVEAL, ScrollFade};

#[derive(Default)]
pub(super) struct GroupFade {
    pub mask: ScrollFade,
    leading_filled: bool,
}

impl GroupFade {
    pub fn update_range(&mut self, previous_maximum: f32, previous_offset: f32, maximum: f32) {
        // Chrome retains the completed forward-filled leading animation when the scroll
        // timeline becomes inactive. An in-flight leading fade and the trailing fade reset.
        if previous_maximum > 0. && maximum == 0. {
            self.leading_filled = previous_offset >= REVEAL;
        } else if maximum > 0. {
            self.leading_filled = false;
        }
    }

    pub fn physical_edges(&self, offset: f32, maximum: f32, rtl: bool) -> (f32, f32) {
        let (start, end) = if maximum > 0. {
            (offset, maximum - offset)
        } else if self.leading_filled {
            (REVEAL, 0.)
        } else {
            (0., 0.)
        };
        if rtl { (end, start) } else { (start, end) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scroll_fade::fade_depth;

    #[test]
    fn edges_use_the_official_fixed_reveal_distance_in_both_directions() {
        let fade = GroupFade::default();
        for (offset, start, end) in [(0., 0., 20.), (24., 5.166_48, 5.166_48), (48., 20., 0.)] {
            for rtl in [false, true] {
                let edges = fade.physical_edges(offset, 48., rtl);
                let expected = if rtl { (end, start) } else { (start, end) };
                assert!((fade_depth(340., edges.0) - expected.0).abs() < 0.001);
                assert!((fade_depth(340., edges.1) - expected.1).abs() < 0.001);
            }
        }
        assert!((fade_depth(200., 96.) - 24.).abs() < 0.001);
    }

    #[test]
    fn only_the_completed_leading_fade_survives_when_overflow_disappears() {
        let mut fade = GroupFade::default();
        for offset in [0., 24., 152., 252., 300.] {
            fade.update_range(0., 0., 300.);
            fade.update_range(300., offset, 0.);
            let depth = if offset >= REVEAL { REVEAL } else { 0. };
            assert_eq!(fade.physical_edges(0., 0., false), (depth, 0.));
            fade.update_range(0., 0., 0.);
            assert_eq!(fade.physical_edges(0., 0., true), (0., depth));
        }
        fade.update_range(0., 0., 48.);
        assert_eq!(fade.physical_edges(0., 48., false), (0., 48.));
        fade.update_range(48., 48., 0.);
        assert_eq!(fade.physical_edges(0., 0., false), (0., 0.));
    }
}
