//! Render contract shared by native popup triggers and their optional render parts.
use crate::{button::ButtonEvents, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Text, TextSelection},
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
    /// Explicit data attributes supplied on the render element take precedence over
    /// popup defaults. This affects source selectors only, never the activation guards.
    fn rendered_attributes(
        _props: &Self::Props<'_>,
    ) -> Option<gfx_ui::var::State<crate::data::Attributes>> {
        None
    }
    /// Opt an inline Hover Card action into placement and pointer hits on its prepared
    /// text fragments. Supply the source range of the actual link, independent of selection.
    fn inline_anchor_source(&self) -> Option<(&Text, TextSelection)> {
        None
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()>;
}
