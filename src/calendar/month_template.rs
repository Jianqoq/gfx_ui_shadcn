//! Authored containers for the retained Calendar month and its date grid.
use super::{
    CalendarDate, CalendarSurface,
    grid::{MonthView, MonthWidget},
};
use gfx_ui::{
    build::{BuildContext, FrameWidget},
    elements::DynMutationBatch,
    var::StateCell,
};
use std::rc::Rc;

type InstallMonth = dyn Fn(&mut DynMutationBatch, Rc<MonthView>) -> gfx_ui::errors::Result<()>;

/// The month and grid containers supplied by the application.
#[derive(Clone)]
pub struct CalendarMonthTemplate(Rc<InstallMonth>);

/// Data for an authored pair of Calendar month and grid containers.
#[derive(Clone)]
pub struct CalendarMonthContext {
    pub index: usize,
    /// The first civil date of the current period. Empty slots have no date.
    pub month: StateCell<Option<CalendarDate>>,
}

impl CalendarMonthTemplate {
    pub fn new<M, G, F>(configure: F) -> Self
    where
        M: CalendarSurface + FrameWidget,
        G: CalendarSurface + FrameWidget,
        F: Fn(
                &mut M,
                &mut G,
                &mut BuildContext,
                CalendarMonthContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let configure = Rc::new(configure);
        Self(Rc::new(move |batch, view| {
            let configure = configure.clone();
            batch
                .push_with::<MonthWidget<M, G>, _>(move |part, ctx| {
                    part.configure(ctx, &view)?;
                    part.configure_authored_roots(ctx, &view, configure.as_ref())
                })
                .map_err(anyhow::Error::new)?;
            Ok(())
        }))
    }

    pub(super) fn install(
        &self,
        batch: &mut DynMutationBatch,
        view: Rc<MonthView>,
    ) -> gfx_ui::errors::Result<()> {
        (self.0)(batch, view)
    }
}
