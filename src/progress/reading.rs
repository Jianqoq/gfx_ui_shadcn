use gfx_ui::lib::taffy::Dimension;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressStatus {
    Indeterminate,
    Progressing,
    Complete,
}
impl ProgressStatus {
    pub(super) fn attribute(self) -> &'static str {
        match self {
            Self::Indeterminate => "indeterminate",
            Self::Progressing => "progressing",
            Self::Complete => "complete",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ProgressReading {
    pub value: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub percent: Option<f64>,
    pub status: ProgressStatus,
}
fn same_number(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan()
}
fn same_optional(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same_number(a, b),
        (None, None) => true,
        _ => false,
    }
}
impl PartialEq for ProgressReading {
    fn eq(&self, other: &Self) -> bool {
        // React's Object.is distinguishes signed zero and treats NaN as unchanged. Ordinary
        // f64 equality dropped the real "0%" -> "-0%" text update in computed native readings.
        same_optional(self.value, other.value)
            && same_number(self.min, other.min)
            && same_number(self.max, other.max)
            && same_optional(self.percent, other.percent)
            && self.status == other.status
    }
}
impl ProgressReading {
    /// Preserve the source domain, including reversed and nonfinite endpoints.
    /// Platform accessibility range validation is separate from the authored reading.
    pub fn new(value: Option<f64>, min: f64, max: f64) -> Self {
        let finite = value.filter(|v| v.is_finite());
        Self {
            value,
            min,
            max,
            percent: finite.map(|v| (v - min) * 100.0 / (max - min)),
            status: match finite {
                Some(v) if v == max => ProgressStatus::Complete,
                Some(_) => ProgressStatus::Progressing,
                None => ProgressStatus::Indeterminate,
            },
        }
    }
    pub fn formatted(self, locale: &crate::number_format::NumberLocale) -> anyhow::Result<String> {
        match self.value {
            None => Ok(String::new()),
            Some(value) => Ok(
                crate::number_format::DefaultPercentFormatter::new(locale)?.format(value / 100.)
            ),
        }
    }
    pub(super) fn aria_value_text(self, formatted: &str) -> String {
        match self.value {
            None => "indeterminate progress".into(),
            Some(_) if !formatted.is_empty() => formatted.to_owned(),
            // Base's template-literal fallback uses ECMAScript Number::toString, including
            // signed zero, exponent spelling and nonfinite values; it is not Intl formatting.
            Some(value) => format!("{}%", ryu_js::Buffer::new().format(value)),
        }
    }
    pub(super) fn dimension(self) -> Dimension {
        // A negative/nonfinite CSS percentage is omitted. Divide before narrowing: a valid
        // native ratio can have a percentage above f32::MAX. Taffy's own range stays unchanged.
        self.percent
            .map(|p| (p / 100.) as f32)
            .filter(|v| v.is_finite() && *v >= 0.)
            .map(Dimension::percent)
            .unwrap_or_else(Dimension::auto)
    }
}
