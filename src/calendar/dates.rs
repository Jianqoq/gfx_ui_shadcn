//! Month and week layout uses the same date windows as the pinned React DayPicker.
use super::{
    CalendarArithmetic, CalendarDate as Date, CalendarProps, CalendarWeekRules,
    CalendarWeekday as Weekday,
};
use jiff::Span;

pub(super) fn days_between(a: Date, b: Date) -> i64 {
    a.duration_until(b).as_secs() / 86_400
}
pub(super) fn days(date: Date, offset: i64) -> Date {
    match Span::new().try_days(offset) {
        Ok(span) => date.saturating_add(span),
        Err(_) if offset < 0 => Date::MIN,
        Err(_) => Date::MAX,
    }
}
pub(super) fn months(date: Date, offset: i64) -> Option<Date> {
    date.checked_add(Span::new().try_months(offset).ok()?).ok()
}
pub(super) fn months_between(a: Date, b: Date) -> i64 {
    (i64::from(b.year()) - i64::from(a.year())) * 12 + i64::from(b.month()) - i64::from(a.month())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Bounds {
    pub start: Option<Date>,
    pub end: Option<Date>,
}
impl Bounds {
    pub fn from_props(p: &CalendarProps, today: Date) -> Self {
        let arithmetic = p.arithmetic.as_ref();
        let default_start = || {
            let start = arithmetic.start_of_year(today);
            arithmetic
                .add_years(start, -100)
                .map_or(Date::MIN, |date| arithmetic.start_of_year(date))
        };
        let start = p
            .start_month
            .map(|date| arithmetic.start_of_month(date))
            .or_else(|| p.caption_layout.years().then(default_start));
        let end = p
            .end_month
            .map(|date| arithmetic.end_of_month(date))
            .or_else(|| {
                p.caption_layout
                    .years()
                    .then(|| arithmetic.end_of_year(today))
            });
        Self { start, end }
    }
    pub fn month(self, date: Date, arithmetic: &dyn CalendarArithmetic) -> Date {
        let date = self.start.map_or(date, |start| date.max(start));
        arithmetic.start_of_month(self.end.map_or(date, |end| date.min(end)))
    }
    pub fn initial_month(self, date: Date, props: &CalendarProps) -> Date {
        let arithmetic = props.arithmetic.as_ref();
        let mut month = arithmetic.start_of_month(date);
        let offset = i64::try_from(props.number_of_months.saturating_sub(1)).unwrap_or(i64::MAX);
        if let Some(end) = self.end
            && arithmetic.months_between(month, end) < offset
        {
            month = arithmetic
                .add_months(arithmetic.start_of_month(end), -offset)
                .unwrap_or(Date::MIN);
        }
        arithmetic.start_of_month(self.start.map_or(month, |start| month.max(start)))
    }
    pub fn contains(self, date: Date) -> bool {
        self.start.is_none_or(|d| date >= d) && self.end.is_none_or(|d| date <= d)
    }
    pub fn directional(self, date: Date, forward: bool) -> Date {
        if forward {
            self.end.map_or(date, |end| date.min(end))
        } else {
            self.start.map_or(date, |start| date.max(start))
        }
    }
}

/// The available date proposals for previous and next navigation.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct CalendarNavigationTargets {
    pub previous: Option<Date>,
    pub next: Option<Date>,
}
impl CalendarNavigationTargets {
    pub(super) fn new(month: Date, bounds: Bounds, p: &CalendarProps) -> Self {
        if p.disable_navigation {
            return Self::default();
        }
        let offset = if p.paged_navigation {
            p.number_of_months as i64
        } else {
            1
        };
        Self {
            previous: bounds
                .start
                .is_none_or(|start| start < month)
                .then(|| p.arithmetic.add_months(month, -offset))
                .flatten(),
            next: bounds
                .end
                .is_none_or(|end| {
                    p.arithmetic.months_between(month, end) >= p.number_of_months as i64
                })
                .then(|| p.arithmetic.add_months(month, offset))
                .flatten(),
        }
    }
}

pub(super) fn week_rules(p: &CalendarProps) -> CalendarWeekRules {
    let mut rules = p.week_rules.unwrap_or_else(|| p.locale.week_rules());
    if p.broadcast_calendar || p.iso_week {
        rules.starts_on = Weekday::Monday;
    }
    if p.iso_week {
        rules.first_week_contains = 4;
    }
    rules
}

pub(super) fn week_start(date: Date, first: Weekday) -> Date {
    let n = (date.weekday().to_sunday_zero_offset() - first.to_sunday_zero_offset()).rem_euclid(7);
    days(date, -i64::from(n))
}
pub(super) fn start_of_display_week(
    date: Date,
    p: &CalendarProps,
    rules: CalendarWeekRules,
) -> Date {
    if p.broadcast_calendar {
        p.arithmetic.start_of_broadcast_week(date)
    } else if p.iso_week {
        p.arithmetic.start_of_iso_week(date)
    } else {
        p.arithmetic.start_of_week(date, rules.starts_on)
    }
}
pub(super) fn end_of_display_week(date: Date, p: &CalendarProps, rules: CalendarWeekRules) -> Date {
    if p.broadcast_calendar {
        p.arithmetic.end_of_broadcast_week(date)
    } else if p.iso_week {
        p.arithmetic.end_of_iso_week(date)
    } else {
        p.arithmetic.end_of_week(date, rules.starts_on)
    }
}
pub(super) fn week_number(date: Date, rules: CalendarWeekRules, iso: bool) -> u8 {
    if iso {
        return date.iso_week_date().week() as u8;
    }
    let anchor = |year| {
        let jan = Date::new(year, 1, rules.first_week_contains as i8).ok()?;
        Some(week_start(jan, rules.starts_on))
    };
    if anchor(date.year() + 1).is_some_and(|start| date >= start) {
        return 1;
    }
    let start = anchor(date.year()).unwrap_or(Date::MIN);
    let start = if date < start {
        anchor(date.year() - 1).unwrap_or(Date::MIN)
    } else {
        start
    };
    (1 + days_between(start, date) / 7) as u8
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct Week {
    pub number: u8,
    pub days: Vec<Date>,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct Month {
    pub date: Option<Date>,
    pub weeks: Vec<Week>,
}
const MAX_MONTH_GRID_DAYS: i64 = 42;

pub(super) fn display(month: Date, bounds: Bounds, p: &CalendarProps) -> Vec<Month> {
    let arithmetic = p.arithmetic.as_ref();
    let visible: Vec<_> = (0..p.number_of_months)
        .map_while(|i| {
            arithmetic
                .add_months(month, i as i64)
                .filter(|m| bounds.end.is_none_or(|end| *m <= end))
        })
        .collect();
    let Some((&first, &last)) = visible.first().zip(visible.last()) else {
        return Vec::new();
    };
    let rules = week_rules(p);
    let start = |date| start_of_display_week(date, p, rules);
    let end = |date| end_of_display_week(arithmetic.end_of_month(date), p, rules);
    // The authored endMonth truncates the global date collection. A bound inferred
    // from a year dropdown only controls which months can be visited.
    let last_week_end = end(last);
    let mut available = p.end_month.map_or(last_week_end, |max| {
        last_week_end.min(arithmetic.end_of_month(max))
    });
    let fixed_count = if p.broadcast_calendar {
        35
    } else {
        MAX_MONTH_GRID_DAYS
    };
    if p.fixed_weeks {
        available = available
            .max(arithmetic.add_days(start(first), fixed_count * visible.len() as i64 - 1));
    }
    let mut result = Vec::with_capacity(visible.len());
    for month in visible {
        let first = start(month);
        let natural = end(month);
        let natural_count = arithmetic
            .days_between(first, natural.min(available))
            .saturating_add(1)
            .max(0);
        let last = if p.fixed_weeks {
            arithmetic
                .add_days(natural, (fixed_count - natural_count).max(0))
                .min(available)
        } else {
            natural.min(available)
        };
        let mut weeks: Vec<Week> = Vec::new();
        // A Gregorian month needs at most six rows. Authored arithmetic must not
        // expand a retained month into an unbounded number of dates.
        let offsets = 0..=arithmetic
            .days_between(first, last)
            .min(MAX_MONTH_GRID_DAYS - 1);
        let days = offsets
            .map(|offset| arithmetic.add_days(first, offset))
            .take_while(|&day| day <= last);
        for day in days {
            let number = arithmetic.week_number(day, rules, p.iso_week);
            if weeks.last().is_none_or(|week| week.number != number) {
                weeks.push(Week {
                    number,
                    days: Vec::with_capacity(7),
                });
            }
            weeks.last_mut().unwrap().days.push(day);
        }
        result.push(Month {
            date: Some(month),
            weeks,
        });
    }
    if p.reverse_months {
        result.reverse();
    }
    result
}
