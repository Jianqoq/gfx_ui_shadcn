//! Exposes the civil-day data used by the retained native grid.
use super::{CalendarContext, CalendarDay, Config, Date, Model, Slot};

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
        Ok(model
            .slot_at(&config, date, display_month)
            .map(|slot| model.describe(slot)))
    }

    /// Activate the exact displayed instance of a date.
    pub fn select_day_at(&self, date: Date, display_month: Date) -> anyhow::Result<bool> {
        let model = self.model()?;
        model.refresh()?;
        let config = model.config()?;
        let Some(slot) = model.interactive_slot_at(&config, date, display_month) else {
            return Ok(false);
        };
        model.activate(slot, config.generation)?;
        Ok(true)
    }

    /// Request native focus for the exact displayed instance of a date.
    /// Accepted requests are delivered after the target slot has committed its layout.
    pub fn focus_day_at(&self, date: Date, display_month: Date) -> anyhow::Result<bool> {
        let model = self.model()?;
        model.refresh()?;
        let config = model.config()?;
        let Some(slot) = model.interactive_slot_at(&config, date, display_month) else {
            return Ok(false);
        };
        model.0.pending_focus.set(Some(slot.key));
        model.invalidate();
        Ok(true)
    }
}

impl Model {
    fn slot_at(&self, config: &Config, date: Date, display_month: Date) -> Option<Slot> {
        let month = config.props.arithmetic.start_of_month(display_month);
        let months = self.0.month_data.borrow();
        let entry = months.iter().find(|entry| entry.date == Some(month))?;
        entry.weeks.iter().find_map(|week| {
            let column = week.days.iter().position(|&day| day == date)?;
            Some(config.slot(month, date, column, week.days.len()))
        })
    }

    fn interactive_slot_at(
        &self,
        config: &Config,
        date: Date,
        display_month: Date,
    ) -> Option<Slot> {
        self.slot_at(config, date, display_month)
            .filter(|slot| config.interactive() && !slot.flags.hidden && !slot.flags.disabled)
    }
}
