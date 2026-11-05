//! Native content-sized multiline editing surface with the official Textarea skin.
pub use crate::text_field::{
    TextFieldEvents as TextareaEvents, TextFieldProps as TextareaProps,
    TextFieldState as TextareaState, TextKeyHandler, TextKeyInput,
};
use crate::{
    form::{Control, FormControl},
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

impl crate::button_group::ButtonGroupMember for Textarea {
    fn set_button_group_item(&mut self, item: crate::button_group::ButtonGroupItem) {
        self.root.set_group_item(item);
    }
    fn manages_group_focus() -> bool {
        true
    }
}

// Keep concrete adapters with their wrapper, so shared text support does not import siblings.
impl FormControl for Textarea {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        self.root.form_control(ctx)
    }
}
