//! Native translation of the official Base Input; editing policy lives in text_field.
pub use crate::text_field::{
    TextFieldEvents as InputEvents, TextFieldProps as InputProps, TextFieldState as InputState,
};
use crate::{
    text_field::{Mode, TextControl},
    theme::Theme,
};
use gfx_ui::{build::BuildContext, macros::component};
#[component(hierarchy:root)]
pub struct Input {
    #[child]
    pub root: TextControl,
}
impl Input {
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputState,
        props: InputProps<'_>,
        events: InputEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .configure(ctx, theme, state, props, events, Mode::SingleLine)
    }
}

impl crate::button_group::ButtonGroupMember for Input {
    fn set_button_group_item(&mut self, item: crate::button_group::ButtonGroupItem) {
        self.root.set_group_item(item);
    }
    fn manages_group_focus() -> bool {
        true
    }
}
