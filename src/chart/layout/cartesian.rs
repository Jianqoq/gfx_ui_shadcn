use super::{Anchor, ChartMarkGeometry, ChartTick, HitMap, Layout, Sample, VerticalAnchor, curves};
use crate::{
    chart::{
        CartesianChart, ChartConfig, ChartPayload, ChartTooltipData, ChartValue, SeriesMark, style,
    },
    theme::{Tokens, alpha},
};
use gfx_ui::{
    Color,
    lib::peniko::kurbo::{
        BezPath, Circle, Line, Point, Rect, RoundedRect, RoundedRectRadii, Shape,
    },
};
use std::collections::HashMap;

const X_AXIS_HEIGHT: f64 = 30.0;

pub(super) fn build(
    layout: &mut Layout,
    chart: &CartesianChart,
    legend: (bool, f32),
    config: &ChartConfig,
    tokens: Tokens,
) {
    let bounds = layout.geometry.plot;
    let x0 = (bounds.x0
        + if chart.y_axis.visible {
            chart.y_axis.width
        } else {
            0.0
        })
    .min(bounds.x1);
    let y0 = (bounds.y0 + if legend.0 { f64::from(legend.1) } else { 0.0 }).min(bounds.y1);
    let y1 = (bounds.y1
        - if chart.x_axis { X_AXIS_HEIGHT } else { 0.0 }
        - if legend.0 { 0.0 } else { f64::from(legend.1) })
    .max(y0);
    let plot = Rect::new(x0, y0, bounds.x1, y1);
    layout.geometry.plot = plot;
    layout.legend = chart
        .series
        .iter()
        .enumerate()
        .map(|(index, series)| {
            ChartPayload::series(
                &series.key,
                None,
                style::paint(config, tokens, &series.key, index),
            )
        })
        .collect();
    layout.legend.sort_by(|a, b| a.name.cmp(&b.name));
    let count = chart.categories.len();
    if count == 0 || plot.width() <= 0.0 || plot.height() <= 0.0 {
        return;
    }

    let (slots, groups) = bar_groups(chart);
    let band = if groups > 0 {
        plot.width() / count as f64
    } else {
        0.0
    };
    let step = if band > 0.0 {
        band
    } else if count > 1 {
        plot.width() / (count - 1) as f64
    } else {
        0.0
    };
    let origin = plot.x0
        + if count == 1 {
            plot.width() / 2.0
        } else {
            band / 2.0
        };
    let x = |index| origin + index as f64 * step;
    let y = |value| plot.y1 - chart.y_axis.fraction(value) * plot.height();

    layout.samples = chart
        .categories
        .iter()
        .enumerate()
        .map(|(index, label)| Sample {
            anchor: Point::new(x(index), plot.center().y),
            data: ChartTooltipData {
                active: true,
                label: Some(label.clone()),
                payload: Vec::new(),
            },
            dots: Vec::new(),
        })
        .collect();
    layout.hit_map = HitMap::Cartesian { step, band };
    if chart.x_axis {
        layout.geometry.x_ticks = chart
            .categories
            .iter()
            .enumerate()
            .map(|(i, label)| ChartTick {
                position: Point::new(x(i), plot.y1 + 14.0),
                label: label.clone(),
                anchor: Anchor::Center,
                vertical: VerticalAnchor::Top,
            })
            .collect();
    }
    for value in chart.y_axis.values() {
        let level = y(value);
        if chart.y_axis.visible {
            let viewport = layout.geometry.viewport;
            let top = 10.0_f64.min(viewport.height() / 2.0);
            layout.geometry.y_ticks.push(ChartTick {
                label: value.to_string(),
                position: Point::new(plot.x0 - 8.0, level.clamp(top, viewport.y1 - top)),
                anchor: Anchor::End,
                vertical: VerticalAnchor::Middle,
            });
        }
        if chart.horizontal_grid {
            layout
                .geometry
                .grid
                .push(Line::new((plot.x0, level), (plot.x1, level)).to_path(0.0));
        }
    }

    let bars = bar_dimensions(band, groups);
    let mut stacks: HashMap<(&str, bool), Vec<Stack>> = HashMap::new();
    for (index, series) in chart.series.iter().enumerate() {
        let color = style::paint(config, tokens, &series.key, index);
        let mut stack = series.stack.as_deref().map(|name| {
            stacks
                .entry((name, slots[index].is_some()))
                .or_insert_with(|| vec![Stack::default(); count])
        });
        let points: Vec<_> = series
            .values
            .iter()
            .enumerate()
            .map(|(i, value)| {
                let value = (*value)?;
                let (base, end) = stack.as_mut().map_or((0.0, value), |s| s[i].add(value));
                layout.samples[i].data.payload.push(ChartPayload::series(
                    &series.key,
                    Some(ChartValue::Number(value)),
                    color,
                ));
                let tip = Point::new(x(i), y(end));
                if slots[index].is_none() {
                    layout.samples[i].dots.push((tip, color));
                }
                Some((Point::new(x(i), y(base)), tip))
            })
            .collect();
        match series.mark {
            SeriesMark::Bar { radii } => {
                let slot = slots[index].unwrap();
                let left = |center: f64| {
                    center - band / 2.0 + bars.offset + slot as f64 * (bars.width + bars.gap)
                };
                for (base, tip) in points.into_iter().flatten() {
                    let x0 = left(base.x);
                    let rect = Rect::new(x0, base.y.min(tip.y), x0 + bars.width, base.y.max(tip.y));
                    if rect.width() <= 0.0 || rect.height() <= 0.0 {
                        continue;
                    }
                    layout
                        .geometry
                        .marks
                        .push(fill(rounded_bar(rect, radii, tip.y > base.y), color));
                }
            }
            SeriesMark::Line {
                curve,
                stroke_width,
                dots,
            } => {
                let path = line_path(&points, curve);
                if !path.is_empty() {
                    layout
                        .geometry
                        .marks
                        .push(stroke(path, color, stroke_width));
                }
                if dots {
                    for (_, tip) in points.into_iter().flatten() {
                        layout
                            .geometry
                            .marks
                            .push(fill(Circle::new(tip, 3.0).to_path(0.01), color));
                    }
                }
            }
            SeriesMark::Area {
                curve,
                fill_opacity,
            } => {
                let mut fill_path = BezPath::new();
                let mut stroke_path = BezPath::new();
                for points in segments(&points) {
                    let upper: Vec<_> = points.iter().flatten().map(|(_, tip)| *tip).collect();
                    let lower: Vec<_> = points
                        .iter()
                        .rev()
                        .flatten()
                        .map(|(base, _)| *base)
                        .collect();
                    curves::curve(&mut fill_path, &upper, curve, false);
                    curves::curve(&mut fill_path, &lower, curve, true);
                    fill_path.close_path();
                    curves::curve(&mut stroke_path, &upper, curve, false);
                }
                if !fill_path.is_empty() {
                    layout
                        .geometry
                        .marks
                        .push(fill(fill_path, alpha(color, fill_opacity)));
                    layout.geometry.marks.push(stroke(stroke_path, color, 1.0));
                }
            }
        }
    }
}

fn line_path(points: &[Option<(Point, Point)>], curve: crate::chart::ChartCurve) -> BezPath {
    let mut path = BezPath::new();
    for segment in segments(points) {
        let top: Vec<_> = segment.iter().flatten().map(|(_, tip)| *tip).collect();
        curves::curve(&mut path, &top, curve, false);
    }
    path
}

fn segments(points: &[Option<(Point, Point)>]) -> impl Iterator<Item = &[Option<(Point, Point)>]> {
    points
        .split(Option::is_none)
        .filter(|points| !points.is_empty())
}

pub(super) fn fill(path: BezPath, color: Color) -> ChartMarkGeometry {
    ChartMarkGeometry {
        path,
        fill: Some(color),
        stroke: None,
    }
}

fn stroke(path: BezPath, color: Color, width: f64) -> ChartMarkGeometry {
    ChartMarkGeometry {
        path,
        fill: None,
        stroke: Some((color, width)),
    }
}

fn rounded_bar(rect: Rect, radii: [f64; 4], reversed: bool) -> BezPath {
    let [tl, tr, br, bl] = radii.map(|r| r.min(rect.width().min(rect.height()) / 2.0));
    let radii = if reversed {
        RoundedRectRadii::new(bl, br, tr, tl)
    } else {
        RoundedRectRadii::new(tl, tr, br, bl)
    };
    RoundedRect::from_rect(rect, radii).to_path(0.01)
}

fn bar_groups(chart: &CartesianChart) -> (Vec<Option<usize>>, usize) {
    let mut groups = 0;
    let mut by_stack = HashMap::new();
    let mut next = || {
        let slot = groups;
        groups += 1;
        slot
    };
    let slots = chart
        .series
        .iter()
        .map(|series| {
            if !matches!(series.mark, SeriesMark::Bar { .. }) {
                return None;
            }
            Some(match series.stack.as_deref() {
                Some(key) => *by_stack.entry(key).or_insert_with(&mut next),
                None => next(),
            })
        })
        .collect();
    (slots, groups)
}

pub(super) struct BarDimensions {
    pub offset: f64,
    pub width: f64,
    pub gap: f64,
}

pub(super) fn bar_dimensions(band: f64, groups: usize) -> BarDimensions {
    let offset = band * 0.1;
    if groups == 0 {
        return BarDimensions {
            offset,
            width: 0.0,
            gap: 0.0,
        };
    }
    let interior = band - 2.0 * offset;
    let gap = if (groups - 1) as f64 * 4.0 < interior {
        4.0
    } else {
        0.0
    };
    let width = (interior - (groups - 1) as f64 * gap) / groups as f64;
    BarDimensions {
        offset,
        width: if width >= 1.0 { width.floor() } else { width },
        gap,
    }
}

#[derive(Clone, Copy, Default)]
struct Stack {
    positive: f64,
    negative: f64,
}

impl Stack {
    fn add(&mut self, value: f64) -> (f64, f64) {
        let total = if value >= 0.0 {
            &mut self.positive
        } else {
            &mut self.negative
        };
        let base = *total;
        *total = (*total + value).clamp(-f64::MAX, f64::MAX);
        (base, *total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::{
        CartesianSeries, ChartAxis, ChartCurve, ChartKind, ChartMargins, ChartSpec,
    };
    use crate::theme::Mode;
    use gfx_ui::lib::peniko::kurbo::PathEl;

    #[test]
    fn grouping_keeps_stack_members_together_and_negative_baselines_separate() {
        let mark = SeriesMark::Bar { radii: [0.0; 4] };
        let series = |key: &str, stack: Option<&str>, value| CartesianSeries {
            key: key.into(),
            values: vec![Some(value)],
            mark,
            stack: stack.map(str::to_owned),
        };
        let mut chart = CartesianChart::new(
            vec!["One".into()],
            vec![
                series("one", Some("stack"), 3.0),
                series("two", Some("stack"), -1.0),
                series("three", None, 2.0),
                series("four", Some("stack"), 2.0),
            ],
            ChartAxis::new(-5.0, 5.0),
        );
        chart.y_axis.visible = false;
        chart.x_axis = false;
        let (slots, count) = bar_groups(&chart);
        assert_eq!(
            (slots, count),
            (vec![Some(0), Some(0), Some(1), Some(0)], 2)
        );
        let spec = ChartSpec {
            kind: ChartKind::Cartesian(chart),
            margins: ChartMargins {
                left: 0.0,
                right: 0.0,
                top: 0.0,
                bottom: 0.0,
            },
        };
        let layout = Layout::build(
            &spec,
            (100.0, 100.0),
            (false, 0.0),
            &ChartConfig::new(),
            Tokens::neutral(Mode::Light),
        );
        let bounds: Vec<_> = layout
            .geometry
            .marks
            .iter()
            .map(|mark| mark.path.bounding_box())
            .collect();
        assert_eq!(
            bounds,
            [
                Rect::new(10.0, 20.0, 48.0, 50.0),
                Rect::new(10.0, 50.0, 48.0, 60.0),
                Rect::new(52.0, 30.0, 90.0, 50.0),
                Rect::new(10.0, 0.0, 48.0, 20.0),
            ]
        );
    }

    #[test]
    fn a_missing_sample_splits_the_curve() {
        let points = [
            Some((Point::ORIGIN, Point::new(1.0, 4.0))),
            None,
            Some((Point::ORIGIN, Point::new(3.0, 2.0))),
            Some((Point::ORIGIN, Point::new(4.0, 1.0))),
        ];
        let path = line_path(&points, ChartCurve::Monotone);
        assert_eq!(
            path.elements(),
            [
                PathEl::MoveTo(Point::new(1.0, 4.0)),
                PathEl::MoveTo(Point::new(3.0, 2.0)),
                PathEl::LineTo(Point::new(4.0, 1.0)),
            ]
        );
    }
}
