//! Base SelectPopup's selected-text alignment and scroll-growth geometry, in logical units.
use crate::{anchored::AnchorRect, direction::Direction};
#[derive(Clone, Copy, Debug)]
pub(super) struct AlignedInput {
    pub trigger: AnchorRect,
    pub value: Option<AnchorRect>,
    /// Item text relative to the positioner, including its current scroll offset.
    pub text: Option<AnchorRect>,
    pub viewport: (f64, f64),
    pub width: f64,
    pub natural_height: f64,
    pub max_height: f64,
    pub direction: Direction,
    pub previous: Option<AlignedPlacement>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    Top,
    Bottom,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct AlignedPlacement {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub scroll: f64,
    pub edge: Edge,
    pub reached_max: bool,
}
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    min.max(value.min(max))
}
fn valid_rect(b: AnchorRect) -> bool {
    [b.x, b.y, b.width, b.height]
        .into_iter()
        .all(f64::is_finite)
        && b.width >= 0.
        && b.height >= 0.
}
pub(super) fn aligned(i: AlignedInput) -> anyhow::Result<Option<AlignedPlacement>> {
    anyhow::ensure!(
        valid_rect(i.trigger)
            && i.value.is_none_or(valid_rect)
            && i.text.is_none_or(valid_rect)
            && [i.viewport.0, i.viewport.1, i.width, i.natural_height]
                .into_iter()
                .all(|n| n.is_finite() && n >= 0.)
            && !i.max_height.is_nan()
            && i.max_height >= 0.,
        "invalid Select alignment geometry"
    );
    let available = i.viewport.1 - 20.;
    let mut x = if i.direction == Direction::Rtl {
        i.trigger.x + i.trigger.width - i.width
    } else {
        i.trigger.x
    };
    let mut offset = 0.;
    if let (Some(value), Some(text)) = (i.value, i.text) {
        x = if i.direction == Direction::Rtl {
            value.x + value.width - text.x - text.width
        } else {
            value.x - text.x
        };
        offset = text.y + text.height / 2. - (value.y - i.trigger.y + value.height / 2.);
    }
    let ideal = available - i.trigger.y + offset + 10.;
    let mut height = available.min(ideal);
    let scroll = ideal - height;
    // The popup's CSS available-height can cap its scroller independently of the positioner.
    // Keep both extents: collapsing them misplaces a selected item in long lists.
    let initial_height = i.natural_height.min(i.max_height);
    // CSS rejects a negative inline height. Base then measures the still naturally sized
    // scroller when choosing between its top and bottom placement branches.
    let sized_height = if height < 0. {
        initial_height
    } else {
        height.min(i.max_height)
    };
    let maximum = (i.natural_height - sized_height).max(0.);
    let top = scroll >= maximum - 1.;
    let measured_height = i
        .previous
        .map_or(initial_height, |previous| previous.height);
    if top {
        height = available.min(measured_height) - (scroll - maximum);
    }
    // These are source UX fallbacks, not layout-engine compensations.
    if i.trigger.y < 20.
        || i.trigger.y + i.trigger.height > available - 20.
        || height.ceil() + 1. < i.natural_height.min(100.)
    {
        return Ok(None);
    }
    let y = if top {
        10. + if measured_height >= available - 20. {
            0.
        } else {
            (available - ideal).max(0.)
        }
    } else {
        i.viewport.1 - height - 10.
    };
    Ok(Some(AlignedPlacement {
        x: clamp(x, 5., i.viewport.0 - 5. - i.width),
        y,
        height,
        scroll: if top {
            (i.natural_height - height.min(i.max_height)).max(0.)
        } else {
            scroll.min((i.natural_height - height.min(i.max_height)).max(0.))
        },
        edge: if top { Edge::Top } else { Edge::Bottom },
        reached_max: i.previous.is_some_and(|previous| previous.reached_max)
            || height.max(100.) == available
            || height >= i.max_height,
    }))
}
impl AlignedPlacement {
    /// Match clearing the aligned positioner's and popup's inline heights on map-size change.
    /// The resulting natural CSS height retains the original top/bottom anchor and growth state.
    pub fn release_height(&mut self, content: f64, max_height: f64) -> anyhow::Result<()> {
        anyhow::ensure!(
            content.is_finite() && content >= 0. && !max_height.is_nan() && max_height >= 0.,
            "invalid Select auto-height geometry"
        );
        let height = content.min(max_height);
        if self.edge == Edge::Bottom {
            self.y += self.height - height;
        }
        self.height = height;
        self.scroll = self.scroll.min((content - height).max(0.));
        Ok(())
    }
    /// Consume scroll as height growth until the source's viewport/CSS cap is reached.
    pub fn scroll_to(
        &mut self,
        offset: f64,
        content: f64,
        viewport_height: f64,
        max_height: f64,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            [offset, content, viewport_height]
                .into_iter()
                .all(|n| n.is_finite() && n >= 0.)
                && !max_height.is_nan()
                && max_height >= 0.,
            "invalid Select scroll geometry"
        );
        let maximum = (content - self.height.min(max_height)).max(0.);
        let offset = clamp(offset, 0., maximum);
        if self.reached_max {
            self.scroll = offset;
            return Ok(());
        }
        let cap = (viewport_height - 20.).min(max_height).max(0.);
        let diff = match self.edge {
            Edge::Top => maximum - offset,
            Edge::Bottom => offset,
        };
        let next = if diff <= 1. {
            self.height + clamp(diff, 0., cap - self.height)
        } else {
            (self.height + diff).min(cap).ceil()
        };
        let delta = next - self.height;
        self.height = next;
        if self.edge == Edge::Bottom {
            self.y -= delta;
        }
        self.scroll = match self.edge {
            Edge::Top => (content - self.height).max(0.),
            Edge::Bottom => clamp(offset - delta, 0., (content - self.height).max(0.)),
        };
        self.reached_max = cap - self.height <= 1.;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rect(v: &serde_json::Value) -> AnchorRect {
        AnchorRect {
            x: v["x"].as_f64().unwrap(),
            y: v["y"].as_f64().unwrap(),
            width: v["width"].as_f64().unwrap(),
            height: v["height"].as_f64().unwrap(),
        }
    }
    #[test]
    fn selected_alignment_and_collision_fallback_match_actual_pinned_browser_geometry() {
        let fixtures = [
            include_str!("../../tests/fixtures/select-positioning-browser.json"),
            include_str!("../../tests/fixtures/select-hidden-placement-browser.json"),
        ];
        for c in fixtures
            .into_iter()
            .flat_map(|fixture| serde_json::from_str::<Vec<serde_json::Value>>(fixture).unwrap())
        {
            let actual = aligned(AlignedInput {
                trigger: rect(&c["trigger"]),
                value: Some(rect(&c["value"])),
                text: Some(rect(&c["text"])),
                viewport: (
                    c["viewport"][0].as_f64().unwrap(),
                    c["viewport"][1].as_f64().unwrap(),
                ),
                width: c["popup"]["width"].as_f64().unwrap(),
                natural_height: c["naturalHeight"].as_f64().unwrap(),
                max_height: c["maxHeight"].as_f64().unwrap(),
                direction: Direction::Ltr,
                previous: None,
            })
            .unwrap();
            assert_eq!(
                actual.is_some(),
                c["aligned"].as_bool().unwrap(),
                "{} {}",
                c["style"],
                c["name"]
            );
            if let Some(p) = actual {
                for (a, b) in [
                    (p.x, c["popup"]["x"].as_f64().unwrap()),
                    (p.y, c["popup"]["y"].as_f64().unwrap()),
                    (p.height, c["positioner"]["height"].as_f64().unwrap()),
                    (p.scroll, c["scroll"].as_f64().unwrap()),
                ] {
                    assert!(
                        (a - b).abs() < 0.03,
                        "{} {}: {a} != {b}",
                        c["style"],
                        c["name"]
                    );
                }
            }
        }
    }
    #[test]
    fn scroll_growth_preserves_its_anchored_edge_and_stops_at_the_cap() {
        let mut p = AlignedPlacement {
            x: 10.,
            y: 10.,
            height: 200.,
            scroll: 800.,
            edge: Edge::Top,
            reached_max: false,
        };
        p.scroll_to(700., 1000., 640., f64::INFINITY).unwrap();
        assert_eq!((p.y, p.height, p.scroll), (10., 300., 700.));
        p.scroll_to(0., 1000., 640., f64::INFINITY).unwrap();
        assert_eq!(
            (p.y, p.height, p.scroll, p.reached_max),
            (10., 620., 380., true)
        );
        p.scroll_to(120., 1000., 640., f64::INFINITY).unwrap();
        assert_eq!((p.y, p.height, p.scroll), (10., 620., 120.));
        let mut p = AlignedPlacement {
            x: 10.,
            y: 430.,
            height: 200.,
            scroll: 0.,
            edge: Edge::Bottom,
            reached_max: false,
        };
        p.scroll_to(100., 1000., 640., 400.).unwrap();
        assert_eq!((p.y, p.height, p.scroll), (330., 300., 0.));
        p.scroll_to(200., 1000., 640., 400.).unwrap();
        assert_eq!(
            (p.y, p.height, p.scroll, p.reached_max),
            (230., 400., 100., true)
        );
        assert!(p.scroll_to(f64::NAN, 1000., 640., 400.).is_err());
    }
    #[test]
    fn absent_text_rtl_oversize_and_invalid_inputs_have_explicit_geometry() {
        let i = AlignedInput {
            trigger: AnchorRect {
                x: 20.,
                y: 200.,
                width: 100.,
                height: 32.,
            },
            value: None,
            text: None,
            viewport: (400., 640.),
            width: 144.,
            natural_height: 200.,
            max_height: f64::INFINITY,
            direction: Direction::Rtl,
            previous: None,
        };
        assert_eq!(aligned(i).unwrap().unwrap().x, 5.);
        assert_eq!(
            aligned(AlignedInput { width: 500., ..i })
                .unwrap()
                .unwrap()
                .x,
            5.
        );
        assert!(
            aligned(AlignedInput {
                width: f64::NAN,
                ..i
            })
            .is_err()
        );
        assert!(
            aligned(AlignedInput {
                natural_height: -1.,
                ..i
            })
            .is_err()
        );
        assert!(
            aligned(AlignedInput {
                viewport: (400., 0.),
                ..i
            })
            .unwrap()
            .is_none()
        );
    }
}
