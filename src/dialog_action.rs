//! Render contract shared by native popup triggers and their optional render parts.
use crate::{button::ButtonEvents, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    var::StateCell,
};

pub struct DialogActionState<'a> {
    pub disabled: &'a StateCell<bool>,
    pub expanded: Option<&'a StateCell<bool>>,
    pub has_popup: bool,
}
/// Installs the supplied activation on the existing root. A custom render part owns its one
/// native hit, focus and semantic target.
pub trait DialogAction: Widget + StyleExt + 'static {
    type Props<'a>;
    fn disabled(props: &Self::Props<'_>) -> StateCell<bool>;
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()>;
}
