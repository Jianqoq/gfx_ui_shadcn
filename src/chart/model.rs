use anyhow::{Result, ensure};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartMargins {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

impl Default for ChartMargins {
    fn default() -> Self {
        Self {
            left: 5.0,
            right: 5.0,
            top: 5.0,
            bottom: 5.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartSpec {
    pub kind: ChartKind,
    pub margins: ChartMargins,
}

impl ChartSpec {
    pub fn new(kind: ChartKind) -> Self {
        Self {
            kind,
            margins: ChartMargins::default(),
        }
    }

    pub(super) fn validate(&self) -> Result<()> {
        let m = self.margins;
        ensure!(
            [m.left, m.right, m.top, m.bottom]
                .into_iter()
                .all(valid_length),
            "Chart margins must be finite and nonnegative"
        );
        match &self.kind {
            ChartKind::Cartesian(chart) => chart.validate(),
            ChartKind::Pie(chart) => {
                validate_sectors(
                    &chart.values,
                    chart.inner_radius,
                    chart.outer_radius,
                    chart.start_angle,
                    chart.end_angle,
                )?;
                ensure!(
                    valid_length(chart.padding_angle) && chart.padding_angle <= 360.0,
                    "Pie padding angle must be in 0..=360"
                );
                Ok(())
            }
            ChartKind::Radar(chart) => {
                chart.axis.validate()?;
                validate_sectors(&chart.values, 0.0, chart.outer_radius, 90.0, -270.0)?;
                ensure!(
                    chart.fill_opacity.is_finite() && (0.0..=1.0).contains(&chart.fill_opacity),
                    "Radar opacity must be in 0..=1"
                );
                Ok(())
            }
            ChartKind::RadialBar(chart) => {
                chart.axis.validate()?;
                validate_sectors(
                    &chart.values,
                    chart.inner_radius,
                    chart.outer_radius,
                    chart.start_angle,
                    chart.end_angle,
                )
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChartKind {
    Cartesian(CartesianChart),
    Pie(PieChart),
    Radar(RadarChart),
    RadialBar(RadialBarChart),
}

/// A numeric scale with optional explicitly authored ticks.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartAxis {
    pub domain: [f64; 2],
    pub ticks: Vec<f64>,
    pub visible: bool,
    /// Width reserved for labels on a Cartesian Y axis.
    pub width: f64,
}

impl ChartAxis {
    pub fn new(min: f64, max: f64) -> Self {
        Self {
            domain: [min, max],
            ticks: Vec::new(),
            visible: true,
            width: 60.0,
        }
    }

    pub(super) fn fraction(&self, value: f64) -> f64 {
        ((value - self.domain[0]) / (self.domain[1] - self.domain[0])).clamp(0.0, 1.0)
    }

    pub(super) fn values(&self) -> Vec<f64> {
        if self.ticks.is_empty() {
            let [min, max] = self.domain;
            (0..=4)
                .map(|i| min + (max - min) * f64::from(i) / 4.0)
                .collect()
        } else {
            self.ticks
                .iter()
                .copied()
                .filter(|value| (self.domain[0]..=self.domain[1]).contains(value))
                .collect()
        }
    }

    fn validate(&self) -> Result<()> {
        let [min, max] = self.domain;
        ensure!(
            min.is_finite() && max.is_finite() && min < max && (max - min).is_finite(),
            "Chart domain must be finite and increasing"
        );
        ensure!(
            valid_length(self.width) && self.ticks.iter().all(|value| value.is_finite()),
            "Chart axis width and ticks must be finite"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartCurve {
    #[default]
    Linear,
    Monotone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SeriesMark {
    /// Radii in clockwise order from the top left.
    Bar { radii: [f64; 4] },
    Line {
        curve: ChartCurve,
        stroke_width: f64,
        dots: bool,
    },
    Area {
        curve: ChartCurve,
        fill_opacity: f32,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CartesianSeries {
    pub key: String,
    /// One value per category. A missing value leaves a gap.
    pub values: Vec<Option<f64>>,
    pub mark: SeriesMark,
    /// Series sharing this key stack in author order with separate positive and negative baselines.
    pub stack: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CartesianChart {
    pub categories: Vec<String>,
    pub series: Vec<CartesianSeries>,
    pub y_axis: ChartAxis,
    pub x_axis: bool,
    pub horizontal_grid: bool,
}

impl CartesianChart {
    pub fn new(categories: Vec<String>, series: Vec<CartesianSeries>, y_axis: ChartAxis) -> Self {
        Self {
            categories,
            series,
            y_axis,
            x_axis: true,
            horizontal_grid: true,
        }
    }

    fn validate(&self) -> Result<()> {
        self.y_axis.validate()?;
        for series in &self.series {
            ensure!(!series.key.is_empty(), "Chart series keys must be nonempty");
            ensure!(
                series.values.len() == self.categories.len()
                    && series
                        .values
                        .iter()
                        .flatten()
                        .all(|value| value.is_finite()),
                "Each chart series must have one finite or missing value per category"
            );
            let valid_mark = match series.mark {
                SeriesMark::Bar { radii } => radii.into_iter().all(valid_length),
                SeriesMark::Line { stroke_width, .. } => valid_length(stroke_width),
                SeriesMark::Area { fill_opacity, .. } => {
                    fill_opacity.is_finite() && (0.0..=1.0).contains(&fill_opacity)
                }
            };
            ensure!(valid_mark, "Invalid chart mark style");
        }
        Ok(())
    }
}

/// One category in a polar series. The key also selects its configured appearance.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartDatum {
    pub key: String,
    pub label: String,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PieChart {
    pub series_key: String,
    pub values: Vec<ChartDatum>,
    /// Fractions of the chart's maximum radius.
    pub inner_radius: f64,
    pub outer_radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub padding_angle: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RadarChart {
    pub series_key: String,
    pub values: Vec<ChartDatum>,
    pub axis: ChartAxis,
    /// Fraction of the chart's maximum radius.
    pub outer_radius: f64,
    pub fill_opacity: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RadialBarChart {
    pub series_key: String,
    pub values: Vec<ChartDatum>,
    pub axis: ChartAxis,
    /// Fractions of the chart's maximum radius.
    pub inner_radius: f64,
    pub outer_radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub background: bool,
}

fn valid_length(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

fn validate_sectors(
    values: &[ChartDatum],
    inner: f64,
    outer: f64,
    start: f64,
    end: f64,
) -> Result<()> {
    ensure!(
        (0.0..=1.0).contains(&inner) && (0.0..=1.0).contains(&outer) && inner <= outer,
        "Chart radii must be ordered fractions in 0..=1"
    );
    ensure!(
        start.is_finite() && end.is_finite() && (end - start).is_finite(),
        "Chart angles must be finite"
    );
    ensure!(
        values
            .iter()
            .all(|datum| !datum.key.is_empty() && datum.value.is_finite()),
        "Polar chart values must have nonempty keys and finite values"
    );
    Ok(())
}
