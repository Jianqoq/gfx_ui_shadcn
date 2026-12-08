//! Retained option data for Calendar's native caption selectors.
use super::super::{
    CalendarArithmetic, CalendarDate, CalendarLocale, dates::Bounds, grid::MonthView,
};
use crate::native_select::{
    NativeSelect, NativeSelectOption, NativeSelectOptionProps, NativeSelectValue,
};
use gfx_ui::{
    errors,
    var::{State, StateCell},
};
use std::{collections::BTreeSet, rc::Rc};

#[derive(PartialEq, Eq)]
struct OptionData {
    value: i16,
    text: String,
    disabled: bool,
}

#[derive(Default)]
pub(super) struct Choices {
    month_view: Option<(Rc<MonthView>, State<NativeSelectValue>)>,
    revision: Option<u64>,
    year: Option<i16>,
    options: Option<Vec<OptionData>>,
}

impl Choices {
    pub(super) fn stop_refresh(&mut self) {
        self.month_view = None;
    }

    pub(super) fn configure(
        &mut self,
        select: &mut NativeSelect,
        view: &Rc<MonthView>,
        month: bool,
        selected: State<NativeSelectValue>,
    ) -> errors::Result<()> {
        self.month_view = month.then(|| (view.clone(), selected.clone()));
        self.options = None;
        self.revision = None;
        self.year = None;
        if month {
            self.refresh(select)
        } else {
            let props = &view.config.props;
            self.replace(
                select,
                year_options(
                    props.arithmetic.as_ref(),
                    props.locale.as_ref(),
                    view.config.bounds,
                ),
                &selected,
            )
        }
    }

    pub(super) fn refresh(&mut self, select: &mut NativeSelect) -> errors::Result<()> {
        let Some((view, selected)) = self.month_view.as_ref() else {
            return Ok(());
        };
        let revision = view.month.revision();
        if self.revision != Some(revision) {
            let date = view.date();
            let year = view.config.props.arithmetic.year_number(date);
            if self.year != Some(year) {
                let entries = month_options(view, date);
                let selected = selected.clone();
                self.replace(select, entries, &selected)?;
                self.year = Some(year);
            }
            self.revision = Some(revision);
        }
        Ok(())
    }

    fn replace(
        &mut self,
        select: &mut NativeSelect,
        entries: Vec<OptionData>,
        selected: &State<NativeSelectValue>,
    ) -> errors::Result<()> {
        if self.options.as_ref() == Some(&entries) {
            return Ok(());
        }
        let mut values = BTreeSet::new();
        if entries.iter().any(|entry| !values.insert(entry.value)) {
            return Err(anyhow::anyhow!("Calendar caption has repeated option values").into());
        }
        let context = select.context();
        let body = select.body_mut().handle();
        let mut batch = body.batch();
        batch.clear().map_err(anyhow::Error::new)?;
        for entry in &entries {
            let context = context.clone();
            let text = entry.text.clone();
            let value = entry.value.to_string();
            let disabled = entry.disabled.then(|| StateCell::new(true));
            let selected = selected.clone();
            batch
                .push_with::<NativeSelectOption, _>(move |option, ctx| {
                    // Replacing the option owners can reset native selectedness when the
                    // controlled value stayed the same. Read its latest value at mount.
                    let is_selected = matches!(
                        &*selected.get_ref(),
                        NativeSelectValue::Single(Some(current)) if *current == value
                    );
                    option.configure(
                        ctx,
                        &context,
                        NativeSelectOptionProps {
                            text: &text,
                            value: Some(&value),
                            disabled: disabled.as_ref(),
                            selected: is_selected.then_some(true),
                            ..Default::default()
                        },
                    )
                })
                .map_err(anyhow::Error::new)?;
        }
        body.submit(batch).map_err(anyhow::Error::new)?;
        self.options = Some(entries);
        Ok(())
    }
}

fn month_options(view: &MonthView, date: super::Date) -> Vec<OptionData> {
    let props = &view.config.props;
    let arithmetic = props.arithmetic.as_ref();
    arithmetic
        .months_in_year(date)
        .into_iter()
        .map(|date| OptionData {
            value: i16::from(arithmetic.month_number(date)) - 1,
            text: props.locale.month(date, true),
            disabled: !view.config.bounds.contains(date),
        })
        .collect()
}

fn year_options(
    arithmetic: &dyn CalendarArithmetic,
    locale: &dyn CalendarLocale,
    bounds: Bounds,
) -> Vec<OptionData> {
    let first = arithmetic.start_of_year(bounds.start.unwrap_or(CalendarDate::MIN));
    let last = arithmetic.end_of_year(bounds.end.unwrap_or(CalendarDate::MAX));
    std::iter::successors((first <= last).then_some(first), |&date| {
        let next = arithmetic.add_years(date, 1)?;
        (date < next && next <= last).then_some(next)
    })
    .map(|date| {
        let year = arithmetic.year_number(date);
        OptionData {
            value: year,
            text: locale.year(year),
            disabled: false,
        }
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::{super::super::EnglishCalendarLocale, *};

    #[test]
    fn year_options_stop_when_the_authored_date_does_not_advance() {
        struct IrregularYearStep;
        impl CalendarArithmetic for IrregularYearStep {
            fn add_years(&self, date: CalendarDate, _: i64) -> Option<CalendarDate> {
                let year = if date.year() < 2026 {
                    2026
                } else {
                    date.year()
                };
                CalendarDate::new(year, 1, 1).ok()
            }
        }
        let options = year_options(
            &IrregularYearStep,
            &EnglishCalendarLocale,
            Bounds {
                start: Some(CalendarDate::new(2024, 4, 1).unwrap()),
                end: Some(CalendarDate::new(2027, 8, 1).unwrap()),
            },
        );
        let years: Vec<_> = options
            .into_iter()
            .map(|option| (option.value, option.text))
            .collect();
        assert_eq!(years, [(2024, "2024".into()), (2026, "2026".into())]);
    }
}
