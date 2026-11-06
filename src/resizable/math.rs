//! Splitter weight calculations for the pinned react-resizable-panels 4.5.8 contract.
//! See assets/MIT-React-Resizable-Panels.txt.
use super::{ResizablePanelProps, types::UnitContext};

pub(super) fn round(value: f64) -> f64 {
    (value * 1000.).round() / 1000.
}
fn equal(a: f64, b: f64) -> bool {
    round(a) == round(b)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Constraint {
    pub default: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub collapsed: Option<f64>,
}
impl Constraint {
    pub fn resolve(props: &ResizablePanelProps, mut units: UnitContext) -> Self {
        units.em = props.font_size;
        Self {
            default: props.default_size.and_then(|v| v.percent(units)),
            min: props.min_size.percent(units).unwrap_or(0.),
            max: props.max_size.percent(units).unwrap_or(100.),
            collapsed: props
                .collapsible
                .then(|| props.collapsed_size.percent(units).unwrap_or(0.)),
        }
    }

    fn limit(self, value: f64) -> f64 {
        let value = if round(value) < self.min {
            match self.collapsed {
                Some(collapsed) if round(value) < round((collapsed + self.min) * 0.5) => collapsed,
                _ => self.min,
            }
        } else {
            value
        };
        round(value.min(self.max))
    }
}

pub(super) fn defaults(constraints: &[Constraint]) -> Vec<f64> {
    let remaining = 100. - constraints.iter().filter_map(|c| c.default).sum::<f64>();
    let flexible = constraints.iter().filter(|c| c.default.is_none()).count();
    let share = if flexible == 0 {
        0.
    } else {
        round(remaining / flexible as f64)
    };
    constraints
        .iter()
        .map(|c| c.default.unwrap_or(share))
        .collect()
}

/// First apply the individual limits, then assign any remainder in physical panel order.
pub(super) fn validate(layout: &mut [f64], constraints: &[Constraint]) {
    if layout.is_empty() {
        return;
    }
    let total = layout.iter().sum::<f64>();
    if total <= 0. || !total.is_finite() {
        let equal = 100. / layout.len() as f64;
        layout.fill(equal);
    } else if !equal(total, 100.) {
        layout
            .iter_mut()
            .for_each(|value| *value = *value / total * 100.);
    }
    let mut remainder = 0.;
    for (value, limit) in layout.iter_mut().zip(constraints) {
        let allowed = limit.limit(*value);
        remainder += *value - allowed;
        *value = allowed;
    }
    for (value, limit) in layout.iter_mut().zip(constraints) {
        if equal(remainder, 0.) {
            break;
        }
        let allowed = limit.limit(*value + remainder);
        remainder -= allowed - *value;
        *value = allowed;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Keyboard,
    Pointer,
    Imperative,
}

/// Grow on one side of the separator and shrink the other. Nearest panes move first;
/// any residual propagates outward. An infeasible snap preserves the last valid layout.
pub(super) fn resize(
    left: usize,
    mut delta: f64,
    initial: &[f64],
    current: &[f64],
    constraints: &[Constraint],
    source: Source,
    next: &mut Vec<f64>,
) -> bool {
    next.clear();
    next.extend_from_slice(initial);
    if equal(delta, 0.) {
        return next != current;
    }
    let negative = delta < 0.;
    let left_side = (0..=left).rev();
    let right_side = left + 1..initial.len();
    // One iterator direction per side without allocating scratch lists on pointer moves.
    let grow = Side::new(negative, left_side.clone(), right_side.clone());
    let shrink = Side::new(!negative, left_side, right_side);
    let grow_pivot = if negative { left + 1 } else { left };
    let shrink_pivot = if negative { left } else { left + 1 };
    delta = delta.abs();

    if source == Source::Keyboard {
        let c = constraints[grow_pivot];
        if c.collapsed
            .is_some_and(|collapsed| equal(initial[grow_pivot], collapsed))
        {
            delta = delta.max(c.min - initial[grow_pivot]);
        }
        let c = constraints[shrink_pivot];
        if let Some(collapsed) = c.collapsed.filter(|_| equal(initial[shrink_pivot], c.min)) {
            delta = delta.max(c.min - collapsed);
        }
    }

    let capacity = grow
        .clone()
        .map(|i| constraints[i].limit(100.) - initial[i])
        .sum::<f64>();
    let target = delta.min(capacity.abs());
    let mut reclaimed: f64 = 0.;
    for i in shrink {
        let proposed = constraints[i].limit(initial[i] - (target - reclaimed.abs()));
        if !equal(proposed, initial[i]) {
            next[i] = proposed;
            reclaimed += initial[i] - proposed;
            if round(reclaimed) >= round(target) {
                break;
            }
        }
    }
    if next == current {
        return false;
    }

    let wanted = initial[grow_pivot] + reclaimed;
    next[grow_pivot] = constraints[grow_pivot].limit(wanted);
    let mut remainder = wanted - next[grow_pivot];
    for i in grow {
        if equal(remainder, 0.) {
            break;
        }
        let allowed = constraints[i].limit(next[i] + remainder);
        remainder -= allowed - next[i];
        next[i] = allowed;
    }
    (round(next.iter().sum::<f64>()) - 100.).abs() <= 0.1 && next != current
}

#[derive(Clone)]
enum Side {
    Left(std::iter::Rev<std::ops::RangeInclusive<usize>>),
    Right(std::ops::Range<usize>),
}
impl Side {
    fn new(
        right: bool,
        left: std::iter::Rev<std::ops::RangeInclusive<usize>>,
        next: std::ops::Range<usize>,
    ) -> Self {
        if right {
            Self::Right(next)
        } else {
            Self::Left(left)
        }
    }
}
impl Iterator for Side {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Left(left) => left.next(),
            Self::Right(right) => right.next(),
        }
    }
}
