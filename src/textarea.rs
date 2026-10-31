//! Native content-sized multiline editing surface with the official Textarea skin.
pub use crate::text_field::{
    TextFieldEvents as TextareaEvents, TextFieldProps as TextareaProps,
    TextFieldState as TextareaState,
};
use crate::{
    text_field::{Mode, TextControl},
    theme::Theme,
};
use gfx_ui::{build::BuildContext, macros::component};
#[component(hierarchy:root)]
pub struct Textarea {
    #[child]
    pub root: TextControl,
}
impl Textarea {
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &TextareaState,
        props: TextareaProps<'_>,
        events: TextareaEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .configure(ctx, theme, state, props, events, Mode::Multiline)
    }
}
