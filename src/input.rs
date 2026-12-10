//! Native translation of the official Base Input; editing policy lives in text_field.
mod file;
pub use file::{FileChangeHandler, FileInput, FileInputProps, FileInputState};
pub use gfx_ui::platform::file_dialog::OpenFileOptions;

pub use crate::text_field::{
    DEFAULT_INPUT_COLUMNS, InputType, TextFieldEvents as InputEvents, TextFieldProps as InputProps,
    TextFieldState as InputState, TextKeyHandler, TextKeyInput,
    TextSubmitHandler as InputSearchHandler,
};
use crate::{
    form::{Control, FormControl},
    text_field::{Mode, TextControl},
    theme::Theme,
};
use gfx_ui::{build::BuildContext, macros::component, var::StateCell};
use std::num::NonZeroU32;

#[component(hierarchy:root,initialize:initialize)]
pub struct Input {
    #[child]
    pub root: TextControl,
    #[default(StateCell::new(DEFAULT_INPUT_COLUMNS))]
    columns: StateCell<NonZeroU32>,
}
impl Input {
    fn initialize(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.columns = Some(self.columns.clone());
        Ok(())
    }

    /// Preferred number of visible characters for an automatically sized single-line input.
    /// Set the returned state to update the live editor. Defaults to 20 columns.
    pub fn columns(&self) -> StateCell<NonZeroU32> {
        self.columns.clone()
    }

    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputState,
        props: InputProps<'_>,
        events: InputEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_typed(ctx, theme, state, props, events, InputType::Text)
    }

    /// Configure native text entry with the matching form constraint.
    pub fn configure_typed(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputState,
        props: InputProps<'_>,
        events: InputEvents,
        kind: InputType,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .configure(ctx, theme, state, props, events, Mode::for_input(kind))
    }

    /// A search input with a handler for Enter and accepted pointer or Escape clears.
    /// Ordinary edits continue to report through `events.on_change`.
    pub fn configure_search(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputState,
        props: InputProps<'_>,
        events: InputEvents,
        on_search: InputSearchHandler,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure_editor(
            ctx,
            theme,
            state,
            props,
            events,
            (Mode::for_input(InputType::Search), Some(on_search)),
        )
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

// Keep concrete adapters with their wrapper, so shared text support does not import siblings.
impl FormControl for Input {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        self.root.form_control(ctx)
    }
}
