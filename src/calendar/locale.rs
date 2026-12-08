use super::{CalendarDate, CalendarDayModifiers, CalendarWeekRules, CalendarWeekday};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarLabel {
    Navigation,
    Previous,
    Next,
    MonthDropdown,
    YearDropdown,
    WeekNumber,
}
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Override the date-fns equivalents for the locale, captions, dropdowns and spoken names.
/// Calendar navigation uses civil dates independently of their formatted text.
pub trait CalendarLocale: 'static {
    fn week_rules(&self) -> CalendarWeekRules {
        CalendarWeekRules::default()
    }
    fn month(&self, date: CalendarDate, short: bool) -> String {
        let month = MONTHS[(date.month() - 1) as usize];
        if short {
            month[..3].to_owned()
        } else {
            month.to_owned()
        }
    }
    fn weekday(&self, day: CalendarWeekday, short: bool) -> String {
        let day = WEEKDAYS[day.to_sunday_zero_offset() as usize];
        if short {
            day[..2].to_owned()
        } else {
            day.to_owned()
        }
    }
    fn caption(&self, date: CalendarDate) -> String {
        format!("{} {}", self.month(date, false), self.year(date.year()))
    }
    /// The spoken name of a displayed date grid.
    fn grid_label(&self, date: CalendarDate) -> String {
        self.caption(date)
    }
    fn day(&self, date: CalendarDate) -> String {
        date.day().to_string()
    }
    fn year(&self, year: i16) -> String {
        year.to_string()
    }
    fn week(&self, week: u8) -> String {
        format!("{week:02}")
    }
    fn week_label(&self, week: u8) -> String {
        format!("Week {week}")
    }
    fn control_label(&self, control: CalendarLabel) -> String {
        match control {
            CalendarLabel::Navigation => "Navigation bar",
            CalendarLabel::Previous => "Go to the Previous Month",
            CalendarLabel::Next => "Go to the Next Month",
            CalendarLabel::MonthDropdown => "Choose the Month",
            CalendarLabel::YearDropdown => "Choose the Year",
            CalendarLabel::WeekNumber => "Week Number",
        }
        .to_owned()
    }
    /// Accessible label for Previous. An unavailable step has no target.
    fn previous_month_label(&self, _target: Option<CalendarDate>) -> String {
        self.control_label(CalendarLabel::Previous)
    }
    /// Accessible label for Next. An unavailable step has no target.
    fn next_month_label(&self, _target: Option<CalendarDate>) -> String {
        self.control_label(CalendarLabel::Next)
    }
    fn day_label(&self, date: CalendarDate, modifiers: CalendarDayModifiers) -> String {
        let day = date.day();
        let suffix = match day {
            1 | 21 | 31 => "st",
            2 | 22 => "nd",
            3 | 23 => "rd",
            _ => "th",
        };
        let today = if modifiers.today { "Today, " } else { "" };
        let selected = if modifiers.selected { ", selected" } else { "" };
        format!(
            "{today}{}, {} {day}{suffix}, {}{selected}",
            self.weekday(date.weekday(), false),
            self.month(date, false),
            self.year(date.year())
        )
    }
    fn gridcell_label(&self, date: CalendarDate, modifiers: CalendarDayModifiers) -> String {
        self.day_label(
            date,
            CalendarDayModifiers {
                today: modifiers.today,
                ..Default::default()
            },
        )
    }
}

#[derive(Clone, Copy, Default)]
pub struct EnglishCalendarLocale;
impl CalendarLocale for EnglishCalendarLocale {}
