//! Group wrappers reuse Input/Textarea's editor, history, form adapter and native input route.
use crate::{
    form::{Control, FormControl},
    input::{Input, InputEvents, InputProps, InputSearchHandler, InputState, InputType},
    textarea::{Textarea, TextareaEvents, TextareaProps, TextareaState},
    theme::Theme,
};
use gfx_ui::{build::BuildContext, macros::component, var::StateCell};
use std::num::NonZeroU32;

macro_rules! control {
    ($name:ident, $inner:ident, $state:ident, $props:ident, $events:ident) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            pub root: $inner,
        }
        impl $name {
            fn initialize(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.root.root.input_group = true;
                Ok(())
            }
            pub fn configure(
                self: &mut Box<Self>,
                ctx: &mut BuildContext,
                theme: &Theme,
                state: &$state,
                props: $props<'_>,
                events: $events,
            ) -> gfx_ui::errors::Result<()> {
                self.root.configure(ctx, theme, state, props, events)
            }
        }
        impl FormControl for $name {
            fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
                self.root.form_control(ctx)
            }
        }
    };
}
control!(InputGroupInput, Input, InputState, InputProps, InputEvents);
impl InputGroupInput {
    /// Preferred number of visible characters for the contained single-line input.
    pub fn columns(&self) -> StateCell<NonZeroU32> {
        self.root.columns()
    }

    /// Configure the same typed editor as Input with the group control's appearance.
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
            .configure_typed(ctx, theme, state, props, events, kind)
    }

    /// Configure a grouped search with a handler for Enter and accepted clears.
    pub fn configure_search(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputState,
        props: InputProps<'_>,
        events: InputEvents,
        on_search: InputSearchHandler,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .configure_search(ctx, theme, state, props, events, on_search)
    }
}
control!(
    InputGroupTextarea,
    Textarea,
    TextareaState,
    TextareaProps,
    TextareaEvents
);
