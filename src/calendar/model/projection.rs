//! Exposes the civil-day data used by the retained native grid.
use super::{CalendarContext, CalendarDay, Date};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarGridMonth {
    pub month: Date,
    pub weeks: Vec<CalendarGridWeek>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarGridWeek {
    pub number: u8,
    pub days: Vec<CalendarDay>,
}

impl CalendarContext {
    /// Read months in their displayed order, including reserved slots for hidden dates.
    /// A date appearing in two grids has separate modifiers for each displayed month.
    pub fn grid(&self) -> anyhow::Result<Vec<CalendarGridMonth>> {
        let model = self.model()?;
        model.refresh()?;
        let config = model.config()?;
        let months = model.0.month_data.borrow();
        Ok(months
            .iter()
            .filter_map(|entry| {
                let month = entry.date?;
                let weeks = entry
                    .weeks
                    .iter()
                    .map(|week| CalendarGridWeek {
                        number: week.number,
                        days: week
                            .days
                            .iter()
                            .enumerate()
                            .map(|(column, &date)| {
                                model.describe(config.slot(month, date, column, week.days.len()))
                            })
                            .collect(),
                    })
                    .collect();
                Some(CalendarGridMonth { month, weeks })
            })
            .collect())
    }

    /// Read one date's modifiers in its requested displayed month without building a grid snapshot.
    pub fn day_at(&self, date: Date, display_month: Date) -> anyhow::Result<Option<CalendarDay>> {
        let model = self.model()?;
        model.refresh()?;
        let config = model.config()?;
        let month = display_month.first_of_month();
        let months = model.0.month_data.borrow();
        let day = months
            .iter()
            .find(|entry| entry.date == Some(month))
            .and_then(|entry| {
                entry.weeks.iter().find_map(|week| {
                    let column = week.days.iter().position(|&day| day == date)?;
                    Some(model.describe(config.slot(month, date, column, week.days.len())))
                })
            });
        Ok(day)
    }
}
