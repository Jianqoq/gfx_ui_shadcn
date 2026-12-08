//! Selection is a civil-day operation. A range's minimum and maximum count nights.
use super::{
    CalendarArithmetic, CalendarDate as Date, CalendarDayModifiers, CalendarWeekday,
    dates::days_between,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarMode {
    #[default]
    None,
    Single {
        required: bool,
    },
    Multiple {
        required: bool,
        min: Option<usize>,
        max: Option<usize>,
    },
    Range {
        required: bool,
        min: u32,
        max: Option<u32>,
        exclude_disabled: bool,
    },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CalendarRange {
    pub from: Option<Date>,
    pub to: Option<Date>,
}
impl CalendarRange {
    pub fn starting(from: Date) -> Self {
        Self {
            from: Some(from),
            to: None,
        }
    }
    pub fn complete(from: Date, to: Date) -> Self {
        Self {
            from: Some(from),
            to: Some(to),
        }
    }
    pub fn contains(self, date: Date) -> bool {
        self.includes(date, false)
    }
    fn includes(self, date: Date, exclude_ends: bool) -> bool {
        match (self.from, self.to) {
            (Some(from), Some(to)) if exclude_ends => date > from.min(to) && date < from.max(to),
            (Some(from), Some(to)) => (from.min(to)..=from.max(to)).contains(&date),
            (Some(endpoint), None) | (None, Some(endpoint)) => !exclude_ends && date == endpoint,
            (None, None) => false,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CalendarSelection {
    #[default]
    None,
    Single(Date),
    Multiple(Vec<Date>),
    Range(CalendarRange),
}
impl CalendarSelection {
    pub fn contains(&self, date: Date) -> bool {
        match self {
            Self::None => false,
            Self::Single(d) => *d == date,
            Self::Multiple(dates) => dates.contains(&date),
            Self::Range(range) => range.contains(date),
        }
    }
    pub(super) fn apply(&self, date: Date, modifiers: &mut CalendarDayModifiers) {
        modifiers.selected = self.contains(date);
        if let Self::Range(range) = self {
            let complete = range.from.is_some() && range.to.is_some();
            modifiers.range_start = complete && range.from == Some(date);
            modifiers.range_end = complete && range.to == Some(date);
            modifiers.range_middle = range.includes(date, true);
        }
    }
    pub(super) fn for_mode(&self, mode: CalendarMode) -> Self {
        match (self, mode) {
            (Self::Single(_), CalendarMode::Single { .. })
            | (Self::Multiple(_), CalendarMode::Multiple { .. })
            | (Self::Range(_), CalendarMode::Range { .. }) => self.clone(),
            _ => Self::None,
        }
    }
}

#[derive(Clone)]
pub enum CalendarMatcher {
    All,
    Date(Date),
    Dates(Vec<Date>),
    Range(CalendarRange),
    Before(Date),
    After(Date),
    /// Both endpoints are excluded. Reversed endpoints match outside the closed range.
    Interval {
        after: Date,
        before: Date,
    },
    Weekdays(Vec<CalendarWeekday>),
    Predicate(Rc<dyn Fn(Date) -> bool>),
}
impl CalendarMatcher {
    pub fn matches(&self, date: Date) -> bool {
        match self {
            Self::All => true,
            Self::Date(value) => *value == date,
            Self::Dates(values) => values.contains(&date),
            Self::Range(range) => range.contains(date),
            Self::Before(end) => date < *end,
            Self::After(start) => date > *start,
            Self::Interval { after, before } if after < before => date > *after && date < *before,
            Self::Interval { after, before } => date > *after || date < *before,
            Self::Weekdays(weekdays) => weekdays.contains(&date.weekday()),
            Self::Predicate(predicate) => predicate(date),
        }
    }
    fn overlaps(&self, from: Date, to: Date) -> bool {
        match self {
            Self::All => true,
            Self::Date(date) => (from..=to).contains(date),
            Self::Dates(dates) => dates.iter().any(|date| (from..=to).contains(date)),
            Self::Range(range) => match (range.from, range.to) {
                (Some(a), Some(b)) => from <= a.max(b) && to >= a.min(b),
                _ => false,
            },
            Self::Before(end) => from < *end,
            Self::After(start) => to > *start,
            Self::Interval { after, before } if after < before => {
                after.tomorrow().is_ok_and(|start| {
                    before
                        .yesterday()
                        .is_ok_and(|end| start.max(from) <= end.min(to))
                })
            }
            Self::Interval { .. } => self.matches(from) || self.matches(to),
            Self::Weekdays(weekdays) => weekdays
                .iter()
                .any(|day| i64::from(from.weekday().until(*day)) <= days_between(from, to)),
            Self::Predicate(predicate) => {
                let mut date = from;
                loop {
                    if predicate(date) {
                        return true;
                    }
                    if date >= to {
                        return false;
                    }
                    let Ok(next) = date.tomorrow() else {
                        return false;
                    };
                    date = next;
                }
            }
        }
    }
}
pub(super) fn matches(matchers: &[CalendarMatcher], date: Date) -> bool {
    matchers.iter().any(|m| m.matches(date))
}

pub(super) fn select(
    mode: CalendarMode,
    selection: &CalendarSelection,
    day: Date,
    disabled: &[CalendarMatcher],
    arithmetic: &dyn CalendarArithmetic,
) -> Option<CalendarSelection> {
    match mode {
        CalendarMode::None => None,
        CalendarMode::Single { required } => Some(if !required && selection.contains(day) {
            CalendarSelection::None
        } else {
            CalendarSelection::Single(day)
        }),
        CalendarMode::Multiple { required, min, max } => {
            let mut days = match selection {
                CalendarSelection::Multiple(days) => days.clone(),
                _ => Vec::new(),
            };
            if days.contains(&day) {
                if min == Some(days.len()) || (required && days.len() == 1) {
                    return None;
                }
                days.retain(|date| *date != day);
            } else {
                if max == Some(days.len()) && matches!(selection, CalendarSelection::Multiple(_)) {
                    days.clear();
                }
                days.push(day);
            }
            Some(CalendarSelection::Multiple(days))
        }
        CalendarMode::Range {
            required,
            min,
            max,
            exclude_disabled,
        } => {
            let initial = match selection {
                CalendarSelection::Range(range) => *range,
                _ => CalendarRange::default(),
            };
            let Some(mut range) = add_to_range(initial, day, min, max, required, arithmetic) else {
                return Some(CalendarSelection::None);
            };
            if exclude_disabled && let (Some(from), Some(to)) = (range.from, range.to) {
                // Closed-form matchers stay O(1) over a long selection. User predicates are
                // called only if a built-in matcher did not already invalidate the range.
                let contains = disabled
                    .iter()
                    .filter(|m| !matches!(m, CalendarMatcher::Predicate(_)))
                    .chain(
                        disabled
                            .iter()
                            .filter(|m| matches!(m, CalendarMatcher::Predicate(_))),
                    )
                    .any(|m| m.overlaps(from, to));
                if contains {
                    range = CalendarRange::starting(day);
                }
            }
            Some(CalendarSelection::Range(range))
        }
    }
}

fn add_to_range(
    range: CalendarRange,
    day: Date,
    min: u32,
    max: Option<u32>,
    required: bool,
    arithmetic: &dyn CalendarArithmetic,
) -> Option<CalendarRange> {
    let start = |day| CalendarRange {
        from: Some(day),
        to: (min == 0).then_some(day),
    };
    let proposed = match (range.from, range.to) {
        (None, None) => start(day),
        (None, Some(_)) => return None,
        (Some(from), None) if from == day => return required.then_some(range),
        (Some(from), None) => CalendarRange::complete(from.min(day), from.max(day)),
        (Some(from), Some(to)) if from == day && to == day => return required.then_some(range),
        (Some(from), Some(to)) if from == day || to == day => start(day),
        (Some(from), Some(to)) if day < from => CalendarRange::complete(day, to),
        (Some(from), Some(_)) => CalendarRange::complete(from, day),
    };
    if let (Some(from), Some(to)) = (proposed.from, proposed.to) {
        let nights = arithmetic.days_between(from, to);
        if max.is_some_and(|max| max > 0 && nights > i64::from(max))
            || (min > 1 && nights < i64::from(min))
        {
            return Some(CalendarRange::starting(day));
        }
    }
    Some(proposed)
}
