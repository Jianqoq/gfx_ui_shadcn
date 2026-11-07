//! Native shadcn Command. Search, virtual highlight and command execution are independent.
mod collection;
mod dialog;
mod input;
mod keyboard;
mod list;
mod model;
mod parts;
mod score;

pub use dialog::{CommandDialog, CommandDialogProps};
pub use input::{CommandInput, CommandInputEvents};
pub use list::CommandList;
pub use model::CommandContext;
pub use parts::{
    CommandEmpty, CommandGroup, CommandGroupProps, CommandItem, CommandItemProps, CommandSeparator,
    CommandShortcut,
};
pub use score::{CommandFilter, default_filter};

use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    text::TextStyle,
    var::{State, StateCell},
};
use model::Model;
use std::rc::Rc;

/// The editor query and highlighted command value. An absent value allows first-item selection.
#[derive(Clone)]
pub struct CommandState {
    pub search: State<String>,
    pub value: State<Option<String>>,
    pub should_filter: StateCell<bool>,
    pub loop_navigation: StateCell<bool>,
    pub disable_pointer_selection: StateCell<bool>,
    pub vim_bindings: StateCell<bool>,
}
impl Default for CommandState {
    fn default() -> Self {
        Self {
            search: State::default(),
            value: State::default(),
            should_filter: StateCell::new(true),
            loop_navigation: StateCell::new(false),
            disable_pointer_selection: StateCell::new(false),
            vim_bindings: StateCell::new(true),
        }
    }
}

#[derive(Clone, Default)]
pub struct CommandProps<'a> {
    pub label: &'a str,
    /// Deliver highlight changes through the callback. Reassign state.value to replace them.
    pub controlled: bool,
    pub filter: Option<CommandFilter>,
}
pub type CommandValueChangeHandler = Rc<dyn Fn(Option<&str>) -> anyhow::Result<()>>;
pub type CommandSelectHandler = Rc<dyn Fn(&str) -> anyhow::Result<()>>;

#[derive(Clone, Default)]
pub struct CommandEvents {
    pub on_value_change: Option<CommandValueChangeHandler>,
}

/// Use the same command parts inline and in CommandDialog. Supply caller-owned typed children.
#[component(hierarchy:root {body},initialize:initialize,prepare:prepare)]
pub struct Command<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub body: W,
    #[default(None)]
    model: Option<Model>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> Command<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        Ok(self.model.as_ref().unwrap().prepare(ctx)?)
    }
    pub fn context(&self) -> CommandContext {
        self.model.as_ref().unwrap().context()
    }
    pub fn body_mut(&mut self) -> &mut W {
        &mut self.body
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CommandState,
        props: CommandProps<'_>,
        events: CommandEvents,
    ) -> gfx_ui::errors::Result<()> {
        let model = self.model.as_ref().unwrap();
        model.validate(ctx)?;
        self.bindings.clear();
        ctx.remove_events(self.id())?;
        model.configure(state, props, events, &self.bindings);
        let tokens = theme.tokens.clone();
        self.root
            .width(pct(100.))
            .flex_direction(flex_column())
            .pad(px(4.))
            .clip_children(true);
        self.body
            .width(pct(100.))
            .flex_direction(flex_column())
            .min_height(px(0.));
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_tab_stop(false);
        self.root
            .border_radius(&self.bindings.cell([tokens.dependency()], move || {
                BorderRadius::all(tokens.get_val().radius * 1.4)
            }));
        let tokens = theme.tokens.clone();
        self.root
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }));
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    family: Some(crate::theme::FONT_FAMILY),
                    font_size: Some(14.),
                    line_height: Some(20.0.into()),
                    color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
                    ..Default::default()
                }),
        )?;
        let command = model.context();
        keyboard::install_focus_keys(ctx, self.root.as_mut(), move || Some(command.clone()), true);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
