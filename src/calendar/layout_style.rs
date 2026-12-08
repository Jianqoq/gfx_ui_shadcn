//! Public styling for the retained Calendar layout frames.
use gfx_ui::{build::BuildContext, elements::Rect, errors};
use std::rc::Rc;

/// Calendar surfaces that contain controls or a group of calendar cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarLayoutPart {
    Months,
    Navigation,
    Previous,
    Next,
    MonthCaption,
    MonthDropdown,
    YearDropdown,
    Weekdays,
    Weeks,
}

type Apply = dyn Fn(CalendarLayoutPart, &mut Rect, &mut BuildContext) -> errors::Result<()>;

/// Refine a native surface after Calendar applies its recipe.
/// The Calendar retains its controls and semantic roles on these same surfaces.
#[derive(Clone)]
pub struct CalendarLayoutStyle(Rc<Apply>);

impl CalendarLayoutStyle {
    pub fn new(
        apply: impl Fn(CalendarLayoutPart, &mut Rect, &mut BuildContext) -> errors::Result<()> + 'static,
    ) -> Self {
        Self(Rc::new(apply))
    }

    pub(super) fn apply(
        &self,
        part: CalendarLayoutPart,
        rect: &mut Rect,
        ctx: &mut BuildContext,
    ) -> errors::Result<()> {
        (self.0)(part, rect, ctx)
    }
}
