use gfx_ui::{lib::taffy::Dimension, semantics::SemanticNumericRange};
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
            && same_optional(self.percent, other.percent)
            && self.status == other.status
    }
}
impl ProgressReading {
    pub fn new(value: Option<f64>, min: f64, max: f64) -> anyhow::Result<Self> {
        Ok(Self::in_domain(value, SemanticNumericRange::new(min, max)?))
    }
    pub(super) fn in_domain(value: Option<f64>, domain: SemanticNumericRange) -> Self {
        let finite = value.filter(|v| v.is_finite());
        Self {
            value,
            percent: finite.map(|v| (v - domain.min()) * 100.0 / (domain.max() - domain.min())),
            status: match finite {
                Some(v) if v == domain.max() => ProgressStatus::Complete,
                Some(_) => ProgressStatus::Progressing,
                None => ProgressStatus::Indeterminate,
            },
        }
    }
    pub fn formatted(self) -> String {
        match self.value {
            None => String::new(),
            Some(v) if v.is_nan() => "NaN%".into(),
            Some(f64::INFINITY) => "∞%".into(),
            Some(f64::NEG_INFINITY) => "-∞%".into(),
            Some(v) => format!("{:.0}%", v.round()),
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
