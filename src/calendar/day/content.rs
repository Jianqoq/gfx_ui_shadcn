//! Installs caller-authored widget contents on a retained date button.
use super::CalendarDay;
use gfx_ui::{
    build::{BuildContext, FrameWidget},
    elements::DynSlotHandle,
    var::StateCell,
};
use std::rc::Rc;

type Install = dyn Fn(&DynSlotHandle, &StateCell<CalendarDay>) -> gfx_ui::errors::Result<()>;

/// An application widget configured once for a physical date slot.
/// Its day source follows the live date and modifiers when the slot is reused.
#[derive(Clone)]
pub struct CalendarDayButtonContent(Rc<Install>);

impl CalendarDayButtonContent {
    pub fn new<W, F>(configure: F) -> Self
    where
        W: FrameWidget + 'static,
        F: Fn(&mut Box<W>, &mut BuildContext, StateCell<CalendarDay>) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let configure = Rc::new(configure);
        Self(Rc::new(move |slot, day| {
            let configure = configure.clone();
            let day = day.clone();
            slot.set_with(move |widget, ctx| configure(widget, ctx, day))
                .map_err(anyhow::Error::new)?;
            Ok(())
        }))
    }

    pub(crate) fn install(
        &self,
        slot: &DynSlotHandle,
        day: &StateCell<CalendarDay>,
    ) -> gfx_ui::errors::Result<()> {
        (self.0)(slot, day)
    }
}
