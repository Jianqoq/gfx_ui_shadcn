//! An authored container for a retained Calendar week row.
use super::{
    CalendarSurface, CalendarWeek,
    grid::{MonthView, WeekRow},
};
use gfx_ui::{
    build::{BuildContext, FrameWidget},
    elements::DynMutationBatch,
    var::StateCell,
};
use std::rc::Rc;

type InstallWeek =
    dyn Fn(&mut DynMutationBatch, Rc<MonthView>, usize) -> gfx_ui::errors::Result<()>;

pub(super) type ConfigureWeek<W> =
    dyn Fn(&mut W, &mut BuildContext, CalendarWeekContext) -> gfx_ui::errors::Result<()>;

/// The native container for each retained week row.
#[derive(Clone)]
pub struct CalendarWeekTemplate(Rc<InstallWeek>);

/// Live dates for one row in a Calendar month.
#[derive(Clone)]
pub struct CalendarWeekContext {
    pub month_index: usize,
    pub row_index: usize,
    pub week: StateCell<Option<CalendarWeek>>,
}

impl CalendarWeekTemplate {
    pub fn new<W, F>(configure: F) -> Self
    where
        W: CalendarSurface + FrameWidget,
        F: Fn(&mut W, &mut BuildContext, CalendarWeekContext) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let configure = Rc::new(configure);
        Self(Rc::new(move |batch, view, row| {
            let configure = configure.clone();
            batch
                .push_with::<WeekRow<W>, _>(move |week, ctx| {
                    week.configure(ctx, &view, row, Some(configure.as_ref()))
                })
                .map_err(anyhow::Error::new)?;
            Ok(())
        }))
    }

    pub(super) fn install(
        &self,
        batch: &mut DynMutationBatch,
        view: Rc<MonthView>,
        row: usize,
    ) -> gfx_ui::errors::Result<()> {
        (self.0)(batch, view, row)
    }
}
