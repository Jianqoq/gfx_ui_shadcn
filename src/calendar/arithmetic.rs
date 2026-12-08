//! The overridable date operations used by Calendar paging and focus.
use super::{CalendarDate, CalendarWeekRules, CalendarWeekday, dates};

/// Override individual operations used by the retained Gregorian calendar.
///
/// Month offsets preserve a first-of-month input. Day offsets enumerate distinct,
/// chronological calendar days. A month view has up to six seven-day rows.
/// Returning `None` from month or year addition signals a date outside the supported range.
pub trait CalendarArithmetic: 'static {
    fn add_days(&self, date: CalendarDate, amount: i64) -> CalendarDate {
        dates::days(date, amount)
    }

    fn add_weeks(&self, date: CalendarDate, amount: i64) -> CalendarDate {
        dates::days(date, amount.saturating_mul(7))
    }

    fn add_months(&self, date: CalendarDate, amount: i64) -> Option<CalendarDate> {
        dates::months(date, amount)
    }

    fn add_years(&self, date: CalendarDate, amount: i64) -> Option<CalendarDate> {
        dates::months(date, amount.saturating_mul(12))
    }

    fn start_of_week(&self, date: CalendarDate, first: CalendarWeekday) -> CalendarDate {
        dates::week_start(date, first)
    }

    fn end_of_week(&self, date: CalendarDate, first: CalendarWeekday) -> CalendarDate {
        dates::days(dates::week_start(date, first), 6)
    }

    fn start_of_broadcast_week(&self, date: CalendarDate) -> CalendarDate {
        dates::broadcast_start(date)
    }

    fn end_of_broadcast_week(&self, date: CalendarDate) -> CalendarDate {
        dates::broadcast_end(date)
    }

    fn days_between(&self, from: CalendarDate, to: CalendarDate) -> i64 {
        dates::days_between(from, to)
    }

    fn week_number(&self, date: CalendarDate, rules: CalendarWeekRules, iso: bool) -> u8 {
        dates::week_number(date, rules, iso)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GregorianCalendarArithmetic;

impl CalendarArithmetic for GregorianCalendarArithmetic {}
