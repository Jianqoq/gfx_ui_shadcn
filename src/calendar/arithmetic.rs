//! The overridable date operations used by Calendar paging and focus.
use super::{CalendarDate, CalendarTimeZone, CalendarWeekRules, CalendarWeekday, dates, today_in};

/// Override individual operations used by the retained civil calendar.
///
/// The defaults implement the Gregorian calendar. Month boundaries and offsets
/// must agree, and day offsets enumerate distinct, chronological civil days.
/// A month view has up to six seven-day rows.
/// Returning `None` from month or year addition signals a date outside the supported range.
pub trait CalendarArithmetic: 'static {
    fn today(&self, time_zone: Option<&CalendarTimeZone>) -> CalendarDate {
        today_in(time_zone)
    }

    fn start_of_month(&self, date: CalendarDate) -> CalendarDate {
        date.first_of_month()
    }

    fn end_of_month(&self, date: CalendarDate) -> CalendarDate {
        date.last_of_month()
    }

    fn start_of_year(&self, date: CalendarDate) -> CalendarDate {
        date.first_of_year()
    }

    fn end_of_year(&self, date: CalendarDate) -> CalendarDate {
        date.last_of_year()
    }

    /// The year value used by the retained caption selector.
    fn year_number(&self, date: CalendarDate) -> i16 {
        date.year()
    }

    /// The one-based month value used by the retained caption selector.
    fn month_number(&self, date: CalendarDate) -> i8 {
        date.month()
    }

    /// Resolve the start of a month chosen through the caption selector.
    fn date_in_month(&self, year: i16, month: i8) -> Option<CalendarDate> {
        CalendarDate::new(year, month, 1).ok()
    }

    /// Month starts offered by the selector in the modeled year of the given date.
    fn months_in_year(&self, date: CalendarDate) -> Vec<CalendarDate> {
        let year = self.year_number(date);
        (1..=12)
            .filter_map(|month| self.date_in_month(year, month))
            .collect()
    }

    /// Resolve the destination when switching the current month to another year.
    fn month_in_year(&self, date: CalendarDate, year: i16) -> Option<CalendarDate> {
        self.date_in_month(year, self.month_number(date))
    }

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
        let first = self.start_of_month(date);
        self.start_of_iso_week(first)
    }

    fn end_of_broadcast_week(&self, date: CalendarDate) -> CalendarDate {
        self.add_months(self.start_of_month(date), 1)
            .map_or(CalendarDate::MAX, |next| {
                self.add_days(self.start_of_broadcast_week(next), -1)
            })
    }

    fn start_of_iso_week(&self, date: CalendarDate) -> CalendarDate {
        dates::week_start(date, CalendarWeekday::Monday)
    }

    fn end_of_iso_week(&self, date: CalendarDate) -> CalendarDate {
        dates::days(self.start_of_iso_week(date), 6)
    }

    fn days_between(&self, from: CalendarDate, to: CalendarDate) -> i64 {
        dates::days_between(from, to)
    }

    fn months_between(&self, from: CalendarDate, to: CalendarDate) -> i64 {
        dates::months_between(self.start_of_month(from), self.start_of_month(to))
    }

    fn week_number(&self, date: CalendarDate, rules: CalendarWeekRules, iso: bool) -> u8 {
        dates::week_number(date, rules, iso)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GregorianCalendarArithmetic;

impl CalendarArithmetic for GregorianCalendarArithmetic {}
