//! Numbering systems for the pinned Calendar display and date announcements.
use super::{
    CalendarDate, CalendarDayModifiers, CalendarLabel, CalendarLocale, CalendarWeekRules,
    CalendarWeekday,
};
use std::rc::Rc;

/// The decimal digit systems accepted by the pinned DayPicker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum CalendarNumerals {
    #[default]
    Latin = 0x0030,
    ArabicIndic = 0x0660,
    ExtendedArabicIndic = 0x06f0,
    Devanagari = 0x0966,
    Bengali = 0x09e6,
    Gurmukhi = 0x0a66,
    Gujarati = 0x0ae6,
    Odia = 0x0b66,
    TamilDecimal = 0x0be6,
    Telugu = 0x0c66,
    Kannada = 0x0ce6,
    Malayalam = 0x0d66,
}

impl CalendarNumerals {
    pub(super) fn apply(self, text: String) -> String {
        if self == Self::Latin || !text.bytes().any(|byte| byte.is_ascii_digit()) {
            return text;
        }
        let zero = self as u32;
        text.chars()
            .map(|ch| {
                if ch.is_ascii_digit() {
                    // Each supported Unicode decimal block has ten contiguous scalar values.
                    char::from_u32(zero + ch as u32 - u32::from(b'0')).unwrap()
                } else {
                    ch
                }
            })
            .collect()
    }
}

pub(super) fn numbered_locale(
    locale: Rc<dyn CalendarLocale>,
    numerals: CalendarNumerals,
) -> Rc<dyn CalendarLocale> {
    if numerals == CalendarNumerals::Latin {
        locale
    } else {
        Rc::new(NumberedLocale { locale, numerals })
    }
}

struct NumberedLocale {
    locale: Rc<dyn CalendarLocale>,
    numerals: CalendarNumerals,
}

impl CalendarLocale for NumberedLocale {
    fn week_rules(&self) -> CalendarWeekRules {
        self.locale.week_rules()
    }
    fn month(&self, date: CalendarDate, short: bool) -> String {
        self.locale.month(date, short)
    }
    fn weekday(&self, day: CalendarWeekday, short: bool) -> String {
        self.locale.weekday(day, short)
    }
    fn caption(&self, date: CalendarDate) -> String {
        self.numerals.apply(self.locale.caption(date))
    }
    fn grid_label(&self, date: CalendarDate) -> String {
        self.numerals.apply(self.locale.grid_label(date))
    }
    fn day(&self, date: CalendarDate) -> String {
        self.numerals.apply(self.locale.day(date))
    }
    fn year(&self, year: i16) -> String {
        self.numerals.apply(self.locale.year(year))
    }
    fn week(&self, week: u8) -> String {
        self.numerals.apply(self.locale.week(week))
    }
    fn week_label(&self, week: u8) -> String {
        // The source week announcement interpolates the raw number rather than formatting it.
        self.locale.week_label(week)
    }
    fn control_label(&self, control: CalendarLabel) -> String {
        self.locale.control_label(control)
    }
    fn previous_month_label(&self, target: Option<CalendarDate>) -> String {
        self.numerals
            .apply(self.locale.previous_month_label(target))
    }
    fn next_month_label(&self, target: Option<CalendarDate>) -> String {
        self.numerals.apply(self.locale.next_month_label(target))
    }
    fn day_label(&self, date: CalendarDate, modifiers: CalendarDayModifiers) -> String {
        self.numerals.apply(self.locale.day_label(date, modifiers))
    }
    fn gridcell_label(&self, date: CalendarDate, modifiers: CalendarDayModifiers) -> String {
        self.numerals
            .apply(self.locale.gridcell_label(date, modifiers))
    }
}
