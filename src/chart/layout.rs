mod cartesian;
mod curves;
mod polar;

use super::{ChartConfig, ChartKind, ChartPayload, ChartSpec, ChartTooltipData};
use crate::theme::Tokens;
use gfx_ui::{
    Color,
    lib::peniko::kurbo::{BezPath, Point, Rect},
};
use std::rc::Rc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartGeometry {
    /// The logical SVG-style viewport, rounded like the browser's responsive chart.
    pub viewport: Rect,
    pub plot: Rect,
    pub x_ticks: Vec<ChartTick>,
    pub y_ticks: Vec<ChartTick>,
    pub polar_ticks: Vec<ChartTick>,
    pub grid: Vec<BezPath>,
    pub marks: Vec<ChartMarkGeometry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartMarkGeometry {
    pub path: BezPath,
    pub fill: Option<Color>,
    pub stroke: Option<(Color, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartTick {
    pub label: String,
    pub position: Point,
    pub(super) anchor: Anchor,
    pub(super) vertical: VerticalAnchor,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Anchor {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum VerticalAnchor {
    Top,
    Middle,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Selection {
    pub index: usize,
    pub anchor: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cursor {
    None,
    Line(f64),
    Band(Rect),
}

#[derive(Clone, Debug)]
struct Sample {
    anchor: Point,
    data: ChartTooltipData,
    dots: Vec<(Point, Color)>,
}

#[derive(Clone, Copy, Debug)]
struct Sector {
    center: Point,
    inner: f64,
    outer: f64,
    start: f64,
    sweep: f64,
}

impl Sector {
    fn contains(self, p: Point) -> bool {
        let offset = p - self.center;
        let radius = offset.hypot();
        if !(self.inner..=self.outer).contains(&radius) || self.sweep == 0.0 {
            return false;
        }
        let angle = (-offset.y).atan2(offset.x).to_degrees();
        ((angle - self.start) * self.sweep.signum()).rem_euclid(360.0) <= self.sweep.abs()
    }
}

#[derive(Default)]
enum HitMap {
    #[default]
    None,
    Cartesian {
        step: f64,
        band: f64,
    },
    Radar {
        center: Point,
        radius: f64,
    },
    Sectors(Vec<Sector>),
    Radial {
        center: Point,
        inner: f64,
        step: f64,
        start: f64,
        sweep: f64,
    },
}

#[derive(Default)]
pub(super) struct Layout {
    pub geometry: ChartGeometry,
    pub legend: Vec<ChartPayload>,
    samples: Vec<Sample>,
    hit_map: HitMap,
    pub polar: bool,
}

#[derive(Clone, Default)]
pub(super) struct RetainedLayout(pub Rc<Layout>);

impl PartialEq for RetainedLayout {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Layout {
    pub fn build(
        spec: &ChartSpec,
        size: (f32, f32),
        legend: (bool, f32),
        config: &ChartConfig,
        tokens: Tokens,
    ) -> Self {
        let viewport = Rect::new(
            0.0,
            0.0,
            f64::from(size.0.round()),
            f64::from(size.1.round()),
        );
        let margin = spec.margins;
        let raw = Rect::new(
            margin.left,
            margin.top,
            viewport.x1 - margin.right,
            viewport.y1 - margin.bottom,
        );
        let plot = Rect::new(raw.x0, raw.y0, raw.x1.max(raw.x0), raw.y1.max(raw.y0));
        let mut layout = Layout {
            geometry: ChartGeometry {
                viewport,
                plot,
                ..Default::default()
            },
            ..Default::default()
        };
        if plot.width() == 0.0 || plot.height() == 0.0 {
            return layout;
        }
        match &spec.kind {
            ChartKind::Cartesian(chart) => {
                cartesian::build(&mut layout, chart, legend, config, tokens)
            }
            ChartKind::Pie(chart) => polar::pie(&mut layout, chart, config, tokens),
            ChartKind::Radar(chart) => polar::radar(&mut layout, chart, config, tokens),
            ChartKind::RadialBar(chart) => polar::radial(&mut layout, chart, config, tokens),
        }
        layout
    }

    pub fn pointer(&self, point: Point) -> Option<Selection> {
        let plot = self.geometry.plot;
        if self.samples.is_empty() {
            return None;
        }
        if let HitMap::Radial {
            center,
            inner,
            step,
            start,
            sweep,
        } = self.hit_map
        {
            // The pinned RadialBarChart selects a categorical radius and keeps the pointer angle.
            // The colored arc's endpoint has no effect on the tooltip's radial band.
            let delta = point - center;
            let distance = delta.hypot();
            let outer = inner + step * self.samples.len() as f64;
            let angle = if distance > 0.0 {
                (-delta.y).atan2(delta.x).to_degrees()
            } else {
                start
            };
            let sector = Sector {
                center,
                inner,
                outer,
                start,
                sweep,
            };
            if !sector.contains(point) || step <= 0.0 {
                return None;
            }
            let index = (((distance - inner) / step) as usize).min(self.samples.len() - 1);
            let radius = inner + (index as f64 + 0.5) * step;
            return Some(Selection {
                index,
                anchor: curves::polar(center, radius, angle),
            });
        }
        let index = match &self.hit_map {
            HitMap::None => return None,
            HitMap::Cartesian { step, .. } if plot.contains(point) => {
                let first = self.samples[0].anchor.x;
                if *step > 0.0 {
                    (((point.x - first) / step).round() as usize).min(self.samples.len() - 1)
                } else {
                    0
                }
            }
            HitMap::Radar { center, radius } => {
                let p = point - *center;
                if p.hypot() > *radius {
                    return None;
                }
                let fraction = (p.x.atan2(-p.y).to_degrees() / 360.0).rem_euclid(1.0);
                ((fraction * self.samples.len() as f64).round() as usize) % self.samples.len()
            }
            HitMap::Sectors(sectors) => sectors.iter().position(|sector| sector.contains(point))?,
            _ => return None,
        };
        let sample = &self.samples[index];
        if sample.data.payload.is_empty() {
            return None;
        }
        let anchor = match self.hit_map {
            HitMap::Cartesian { .. } => Point::new(sample.anchor.x, point.y),
            HitMap::Radar { .. } => point,
            _ => sample.anchor,
        };
        Some(Selection { index, anchor })
    }

    pub fn at_index(&self, index: usize) -> Option<Selection> {
        let sample = self.samples.get(index)?;
        (!sample.data.payload.is_empty()).then_some(Selection {
            index,
            anchor: sample.anchor,
        })
    }

    pub fn keyboard(&self, previous: Option<usize>, forward: bool) -> Option<Selection> {
        let count = self.samples.len();
        if forward {
            let first = previous.map_or(0, |index| index.saturating_add(1));
            (first..count).find_map(|index| self.at_index(index))
        } else {
            (0..previous.unwrap_or(count).min(count))
                .rev()
                .find_map(|index| self.at_index(index))
        }
    }

    pub fn data(&self, selection: Option<Selection>) -> ChartTooltipData {
        selection
            .and_then(|selection| self.samples.get(selection.index))
            .map_or_else(ChartTooltipData::default, |sample| sample.data.clone())
    }

    pub fn cursor(&self, index: usize) -> Cursor {
        let Some(sample) = self.samples.get(index) else {
            return Cursor::None;
        };
        let plot = self.geometry.plot;
        match self.hit_map {
            HitMap::Cartesian { band, .. } if band > 0.0 => Cursor::Band(Rect::new(
                sample.anchor.x - band / 2.0,
                plot.y0 + 0.5,
                sample.anchor.x + band / 2.0,
                (plot.y1 - 0.5).max(plot.y0 + 0.5),
            )),
            HitMap::Cartesian { .. } => Cursor::Line(sample.anchor.x),
            _ => Cursor::None,
        }
    }

    pub fn dots(&self, index: usize) -> &[(Point, Color)] {
        self.samples
            .get(index)
            .map_or(&[], |sample| sample.dots.as_slice())
    }
}

/// Recharts offsets each side by ten pixels and flips at the data viewport's trailing edges.
pub(super) fn tooltip_position(plot: Rect, anchor: Point, size: (f32, f32)) -> Point {
    let offset = |min: f64, max: f64, at: f64, size: f64| {
        let positive = at + 10.0;
        if positive + size > max {
            (at - 10.0_f64 - size).max(min)
        } else {
            positive.max(min)
        }
    };
    Point::new(
        offset(plot.x0, plot.x1, anchor.x, f64::from(size.0)),
        offset(plot.y0, plot.y1, anchor.y, f64::from(size.1)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_flips_at_each_edge_and_clamps_when_larger_than_plot() {
        let plot = Rect::new(12.0, 8.0, 320.0, 260.0);
        assert_eq!(
            tooltip_position(plot, Point::new(100.0, 100.0), (128.0, 66.0)),
            Point::new(110.0, 110.0)
        );
        assert_eq!(
            tooltip_position(plot, Point::new(300.0, 250.0), (128.0, 66.0)),
            Point::new(162.0, 174.0)
        );
        assert_eq!(
            tooltip_position(plot, Point::new(300.0, 250.0), (400.0, 400.0)),
            Point::new(12.0, 8.0)
        );
    }

    #[test]
    fn sector_hit_testing_wraps_angles_and_rejects_the_donut_hole() {
        let sector = Sector {
            center: Point::ORIGIN,
            inner: 5.0,
            outer: 10.0,
            start: 350.0,
            sweep: 20.0,
        };
        assert!(sector.contains(Point::new(8.0, 0.0)));
        assert!(!sector.contains(Point::new(0.0, -8.0)));
        assert!(!sector.contains(Point::new(2.0, 0.0)));
        let clockwise = Sector {
            start: 10.0,
            sweep: -20.0,
            ..sector
        };
        assert!(clockwise.contains(Point::new(8.0, 0.0)));
        assert!(!clockwise.contains(Point::new(0.0, -8.0)));
    }
}
