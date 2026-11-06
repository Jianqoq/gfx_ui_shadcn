use gfx_ui_shadcn::{
    chart::{
        CartesianChart, CartesianSeries, ChartAxis, ChartColor, ChartConfig, ChartCurve,
        ChartDatum, ChartIndicator, ChartKind, ChartLegendOptions, ChartMargins, ChartPaint,
        ChartPlotProps, ChartSeriesStyle, ChartSpec, ChartToken, ChartTooltipOptions, PieChart,
        RadarChart, RadialBarChart, SeriesMark,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

pub(super) struct Case {
    pub profile: String,
    pub kind: String,
    pub width: u32,
    style: Style,
    mode: Mode,
}

impl Case {
    pub fn current() -> Self {
        let profile = std::env::var("SHADCN_CHART").unwrap_or_else(|_| "nova-light-700".into());
        let kind = std::env::var("SHADCN_CHART_KIND").unwrap_or_else(|_| "bar".into());
        let mut parts = profile.split('-');
        let style = if parts.next() == Some("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if parts.next() == Some("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let width = parts
            .next()
            .and_then(|width| width.parse().ok())
            .unwrap_or(700);
        Self {
            profile,
            kind,
            width,
            style,
            mode,
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::new(self.mode, self.style)
    }

    pub fn chart(&self) -> anyhow::Result<(ChartConfig, ChartPlotProps)> {
        let data: Vec<Value> =
            serde_json::from_str(include_str!("../../tests/fixtures/chart-data.json"))?;
        let text = |datum: &Value, key: &str| datum[key].as_str().unwrap().to_owned();
        let values = |key: &str, label: &str, count| {
            data.iter()
                .take(count)
                .map(|row| ChartDatum {
                    key: text(row, "key"),
                    label: text(row, label),
                    value: row[key].as_f64().unwrap(),
                })
                .collect::<Vec<_>>()
        };
        let color = |label: String, color| ChartSeriesStyle {
            label: Some(label),
            color: Some(color),
            icon: None,
        };
        let mut config = ChartConfig::from([
            (
                "desktop".into(),
                color("Desktop".into(), ChartToken::One.into()),
            ),
            (
                "mobile".into(),
                color(
                    "Mobile".into(),
                    ChartColor::themed(
                        ChartPaint::Token(ChartToken::Two),
                        ChartPaint::Token(ChartToken::Three),
                    ),
                ),
            ),
        ]);
        let sectors = values("desktop", "month", 4);
        for (datum, token) in sectors.iter().zip([
            ChartToken::One,
            ChartToken::Two,
            ChartToken::Three,
            ChartToken::Four,
        ]) {
            config.insert(datum.key.clone(), color(datum.label.clone(), token.into()));
        }
        let stacked = matches!(self.kind.as_str(), "stack" | "area");
        let max = if stacked { 600.0 } else { 400.0 };
        let axis = ChartAxis {
            visible: self.kind == "line",
            width: 36.0,
            ticks: (0..=4).map(|index| f64::from(index) * max / 4.0).collect(),
            ..ChartAxis::new(0.0, max)
        };
        let series_key = "desktop".to_owned();
        let kind = match self.kind.as_str() {
            "pie" => ChartKind::Pie(PieChart {
                series_key,
                values: sectors,
                inner_radius: 0.38,
                outer_radius: 0.76,
                start_angle: 0.0,
                end_angle: 360.0,
                padding_angle: 2.0,
            }),
            "radar" => ChartKind::Radar(RadarChart {
                series_key,
                values: values("desktop", "short", data.len()),
                axis,
                outer_radius: 0.72,
                fill_opacity: 0.45,
            }),
            "radial" => ChartKind::RadialBar(RadialBarChart {
                series_key,
                values: sectors,
                axis,
                inner_radius: 0.28,
                outer_radius: 0.90,
                start_angle: 90.0,
                end_angle: -270.0,
                background: true,
            }),
            "bar" | "stack" | "line" | "area" => {
                let series = ["desktop", "mobile"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, key)| {
                        let mark = match self.kind.as_str() {
                            "stack" => SeriesMark::Bar {
                                radii: if i == 0 {
                                    [0.0; 4]
                                } else {
                                    [4.0, 4.0, 0.0, 0.0]
                                },
                            },
                            "line" => SeriesMark::Line {
                                curve: if i == 0 {
                                    ChartCurve::Monotone
                                } else {
                                    ChartCurve::Linear
                                },
                                stroke_width: 2.0,
                                dots: false,
                            },
                            "area" => SeriesMark::Area {
                                curve: ChartCurve::Monotone,
                                fill_opacity: 0.35,
                            },
                            _ => SeriesMark::Bar { radii: [4.0; 4] },
                        };
                        CartesianSeries {
                            key: key.into(),
                            values: data.iter().map(|row| row[key].as_f64()).collect(),
                            mark,
                            stack: stacked.then(|| "devices".into()),
                        }
                    })
                    .collect();
                let categories = data.iter().map(|row| text(row, "short")).collect();
                ChartKind::Cartesian(CartesianChart::new(categories, series, axis))
            }
            _ => anyhow::bail!("Unknown Chart example {}", self.kind),
        };
        let legend = matches!(kind, ChartKind::Cartesian(_)).then(ChartLegendOptions::default);
        let tooltip = Some(ChartTooltipOptions {
            cursor: legend.is_some(),
            hide_label: self.kind == "radial",
            indicator: match self.kind.as_str() {
                "pie" => ChartIndicator::Dashed,
                "area" => ChartIndicator::Line,
                _ => ChartIndicator::Dot,
            },
            name_key: matches!(self.kind.as_str(), "pie" | "radial").then(|| "key".into()),
            label_key: (self.kind == "pie").then(|| "key".into()),
            ..Default::default()
        });
        let spec = ChartSpec {
            kind,
            margins: ChartMargins {
                left: 12.0,
                right: 12.0,
                top: 8.0,
                bottom: 0.0,
            },
        };
        Ok((
            config,
            ChartPlotProps {
                spec,
                legend,
                tooltip,
                accessible_name: "Device activity".into(),
            },
        ))
    }
}
