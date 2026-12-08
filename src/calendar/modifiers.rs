//! Named date rules consumed by authored Calendar styles and events.
use super::{CalendarDate, CalendarMatcher, selection::matches};
use std::{collections::BTreeMap, rc::Rc};

/// Application-owned labels for dates, such as booked weekends or release days.
#[derive(Clone, Default)]
pub struct CalendarModifiers(Rc<BTreeMap<String, Vec<CalendarMatcher>>>);

impl CalendarModifiers {
    /// Assign a name to one or more alternative matchers.
    pub fn with(
        mut self,
        name: impl Into<String>,
        rules: impl IntoIterator<Item = CalendarMatcher>,
    ) -> Self {
        Rc::make_mut(&mut self.0).insert(name.into(), rules.into_iter().collect());
        self
    }

    pub fn on(&self, date: CalendarDate) -> CalendarDateModifiers<'_> {
        CalendarDateModifiers { date, rules: self }
    }
}

/// A read-only view of the configured names for one civil day.
#[derive(Clone, Copy)]
pub struct CalendarDateModifiers<'a> {
    date: CalendarDate,
    rules: &'a CalendarModifiers,
}

impl<'a> CalendarDateModifiers<'a> {
    pub fn contains(&self, name: &str) -> bool {
        self.rules
            .0
            .get(name)
            .is_some_and(|rules| matches(rules, self.date))
    }

    pub fn names(self) -> impl Iterator<Item = &'a str> {
        self.rules
            .0
            .iter()
            .filter_map(move |(name, rules)| matches(rules, self.date).then_some(name.as_str()))
    }
}
