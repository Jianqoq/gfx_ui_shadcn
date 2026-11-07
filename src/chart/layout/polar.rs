use super::{
    Anchor, ChartMarkGeometry, ChartTick, HitMap, Layout, Sample, Sector, VerticalAnchor,
    cartesian, curves,
};
use crate::{
    chart::{
        ChartConfig, ChartDatum, ChartPayload, ChartTooltipData, ChartValue, PieChart, RadarChart,
        RadialBarChart, style,
    },
    theme::{Tokens, alpha},
};
use gfx_ui::{
    Color,
    lib::peniko::kurbo::{BezPath, Line, Point, Rect, Shape},
};

pub(super) fn pie(layout: &mut Layout, chart: &PieChart, config: &ChartConfig, tokens: Tokens) {
    layout.polar = true;
    let bounds = layout.geometry.plot;
    let center = bounds.center();
    let radius = max_radius(bounds);
    let mut sweep = (chart.end_angle - chart.start_angle).clamp(-360.0, 360.0);
    let positive = chart
        .values
        .iter()
        .filter(|datum| datum.value > 0.0)
        .count();
    if positive == 0 || sweep == 0.0 || chart.inner_radius == chart.outer_radius {
        return;
    }
    let largest = chart
        .values
        .iter()
        .map(|datum| datum.value)
        .fold(0.0_f64, f64::max);
    let total: f64 = chart
        .values
        .iter()
        .filter(|datum| datum.value > 0.0)
        .map(|datum| datum.value / largest)
        .sum();
    let gaps = if sweep.abs() == 360.0 {
        positive
    } else {
        positive - 1
    };
    let padding = if positive == 1 {
        0.0
    } else {
        chart.padding_angle.copysign(sweep)
    };
    let pad_total = padding * gaps as f64;
    if pad_total.abs() >= sweep.abs() {
        return;
    }
    sweep -= pad_total;
    let mut start = chart.start_angle.rem_euclid(360.0);
    let mut sectors = Vec::with_capacity(positive);
    for (index, datum) in chart
        .values
        .iter()
        .enumerate()
        .filter(|(_, datum)| datum.value > 0.0)
    {
        let color = style::paint(config, tokens, &datum.key, index);
        let sector = Sector {
            center,
            inner: radius * chart.inner_radius,
            outer: radius * chart.outer_radius,
            start,
            sweep: sweep * (datum.value / largest) / total,
        };
        start += sector.sweep + padding;
        push_sector(
            layout,
            &mut sectors,
            sector,
            &chart.series_key,
            datum,
            color,
        );
    }
    layout.hit_map = HitMap::Sectors(sectors);
}

pub(super) fn radar(layout: &mut Layout, chart: &RadarChart, config: &ChartConfig, tokens: Tokens) {
    layout.polar = true;
    let count = chart.values.len();
    if count == 0 || chart.outer_radius == 0.0 {
        return;
    }
    let center = layout.geometry.viewport.center();
    let radius = max_radius(layout.geometry.plot) * chart.outer_radius;
    let angle = |index| 90.0 - index as f64 * 360.0 / count as f64;
    let ring = |r| polygon((0..count).map(|i| curves::polar(center, r, angle(i))));
    for index in 0..count {
        let end = curves::polar(center, radius, angle(index));
        layout
            .geometry
            .grid
            .push(Line::new(center, end).to_path(0.0));
    }
    for tick in chart.axis.values().into_iter().rev() {
        layout
            .geometry
            .grid
            .push(ring(radius * chart.axis.fraction(tick)));
    }

    let color = style::paint(config, tokens, &chart.series_key, 0);
    layout
        .legend
        .push(ChartPayload::series(&chart.series_key, None, color));
    let mut mark = Vec::with_capacity(count);
    for (index, datum) in chart.values.iter().enumerate() {
        let theta = angle(index);
        let tip = curves::polar(center, radius * chart.axis.fraction(datum.value), theta);
        let at = curves::polar(center, radius + 8.0, theta);
        let anchor = if at.x > center.x + 0.01 {
            Anchor::Start
        } else if at.x < center.x - 0.01 {
            Anchor::End
        } else {
            Anchor::Center
        };
        let (sin, cos) = theta.to_radians().sin_cos();
        let vertical = if cos.abs() <= std::f64::consts::FRAC_1_SQRT_2 {
            if sin > 0.0 {
                VerticalAnchor::Bottom
            } else {
                VerticalAnchor::Top
            }
        } else {
            VerticalAnchor::Middle
        };
        mark.push(tip);
        layout.geometry.polar_ticks.push(ChartTick {
            label: datum.label.clone(),
            position: at,
            anchor,
            vertical,
        });
        layout.samples.push(Sample {
            anchor: tip,
            data: ChartTooltipData {
                active: true,
                label: Some(datum.label.clone()),
                payload: vec![ChartPayload::series(
                    &chart.series_key,
                    Some(ChartValue::Number(datum.value)),
                    color,
                )],
            },
            dots: Vec::new(),
        });
    }
    layout.geometry.marks.push(ChartMarkGeometry {
        path: polygon(mark.into_iter()),
        fill: Some(alpha(color, chart.fill_opacity)),
        stroke: Some((color, 1.0)),
    });
    layout.hit_map = HitMap::Radar { center, radius };
}

pub(super) fn radial(
    layout: &mut Layout,
    chart: &RadialBarChart,
    config: &ChartConfig,
    tokens: Tokens,
) {
    layout.polar = true;
    if chart.values.is_empty() || chart.inner_radius == chart.outer_radius {
        return;
    }
    let sweep = (chart.end_angle - chart.start_angle).clamp(-360.0, 360.0);
    let start = chart.start_angle.rem_euclid(360.0);
    let radius = max_radius(layout.geometry.plot);
    let center = layout.geometry.viewport.center();
    let band = radius * (chart.outer_radius - chart.inner_radius) / chart.values.len() as f64;
    let bar = cartesian::bar_dimensions(band, 1);
    let radius_start = radius * chart.inner_radius;
    let baseline = chart.axis.fraction(0.0);
    for (index, datum) in chart.values.iter().enumerate() {
        let inner = radius_start + index as f64 * band + bar.offset;
        let outer = inner + bar.width;
        if chart.background {
            layout.geometry.marks.push(cartesian::fill(
                curves::sector(center, inner, outer, start, sweep),
                tokens.muted,
            ));
        }
        let color = style::paint(config, tokens, &datum.key, index);
        let sector = Sector {
            center,
            inner,
            outer,
            start: start + sweep * baseline,
            sweep: sweep * (chart.axis.fraction(datum.value) - baseline),
        };
        if sector.sweep != 0.0 {
            layout.geometry.marks.push(cartesian::fill(
                curves::sector(center, inner, outer, sector.start, sector.sweep),
                color,
            ));
        }
        let midpoint = radius_start + (index as f64 + 0.5) * band;
        push_sample(
            layout,
            &chart.series_key,
            datum,
            color,
            curves::polar(center, midpoint, sector.start + sector.sweep / 2.0),
        );
    }
    layout.hit_map = HitMap::Radial {
        center,
        inner: radius_start,
        step: band,
        start,
        sweep,
    };
}

fn max_radius(plot: Rect) -> f64 {
    plot.width().min(plot.height()) / 2.0
}

fn polygon(points: impl Iterator<Item = Point>) -> BezPath {
    let mut path = BezPath::new();
    for (i, point) in points.enumerate() {
        if i == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    if !path.is_empty() {
        path.close_path();
    }
    path
}

fn push_sector(
    layout: &mut Layout,
    sectors: &mut Vec<Sector>,
    sector: Sector,
    key: &str,
    datum: &ChartDatum,
    color: Color,
) {
    layout.geometry.marks.push(cartesian::fill(
        curves::sector(
            sector.center,
            sector.inner,
            sector.outer,
            sector.start,
            sector.sweep,
        ),
        color,
    ));
    let anchor = curves::polar(
        sector.center,
        (sector.inner + sector.outer) / 2.0,
        sector.start + sector.sweep / 2.0,
    );
    push_sample(layout, key, datum, color, anchor);
    sectors.push(sector);
}

fn push_sample(layout: &mut Layout, key: &str, datum: &ChartDatum, color: Color, anchor: Point) {
    let mut entry = ChartPayload::series(key, Some(ChartValue::Number(datum.value)), color);
    entry.name = Some(datum.key.clone());
    entry.fill = Some(color);
    entry.datum_fields.insert("key".into(), datum.key.clone());
    entry
        .datum_fields
        .insert("label".into(), datum.label.clone());
    let mut legend_entry = entry.clone();
    legend_entry.data_key = Some(datum.key.clone());
    layout.legend.push(legend_entry);
    layout.samples.push(Sample {
        anchor,
        data: ChartTooltipData {
            active: true,
            label: None,
            payload: vec![entry],
        },
        dots: Vec::new(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        chart::{ChartKind, ChartSpec},
        theme::Mode,
    };

    #[test]
    fn radial_hover_uses_the_full_band_and_keeps_the_pointer_angle() {
        let datum = |key: &str, value| ChartDatum {
            key: key.into(),
            label: key.into(),
            value,
        };
        let spec = ChartSpec::new(ChartKind::RadialBar(RadialBarChart {
            series_key: "total".into(),
            values: vec![datum("zero", 0.0), datum("other", 8.0)],
            axis: crate::chart::ChartAxis::new(0.0, 10.0),
            inner_radius: 0.2,
            outer_radius: 0.8,
            start_angle: 90.0,
            end_angle: -270.0,
            background: true,
        }));
        let layout = Layout::build(
            &spec,
            (200.0, 200.0),
            (false, 0.0),
            &ChartConfig::new(),
            Tokens::neutral(Mode::Light),
        );
        let selected = layout.pointer(Point::new(100.0, 128.0)).unwrap();
        assert_eq!(selected.index, 0);
        assert!((selected.anchor.y - 133.25).abs() < 1e-10);
        assert_eq!(
            layout.data(Some(selected)).payload[0].value,
            Some(ChartValue::Number(0.0))
        );
        assert!(layout.pointer(Point::new(100.0, 102.0)).is_none());
    }

    #[test]
    fn zero_values_do_not_consume_a_padding_gap_or_create_a_hit_target() {
        let datum = |key: &str, value| ChartDatum {
            key: key.into(),
            label: key.into(),
            value,
        };
        let spec = ChartSpec::new(ChartKind::Pie(PieChart {
            series_key: "total".into(),
            values: vec![datum("empty", 0.0), datum("full", 8.0)],
            inner_radius: 0.5,
            outer_radius: 0.8,
            start_angle: 0.0,
            end_angle: 360.0,
            padding_angle: 5.0,
        }));
        let layout = Layout::build(
            &spec,
            (200.0, 200.0),
            (false, 0.0),
            &ChartConfig::new(),
            Tokens::neutral(Mode::Light),
        );
        assert_eq!(layout.geometry.marks.len(), 1);
        assert!(layout.pointer(Point::new(100.0, 100.0)).is_none());
        for point in [(157.0, 100.0), (100.0, 43.0), (43.0, 100.0)] {
            let data = layout.data(layout.pointer(point.into()));
            assert_eq!(data.payload[0].name.as_deref(), Some("full"));
        }
    }
}
