//! The date button keeps native Button activation while projecting calendar-specific paint.
mod content;

use super::{CalendarDay, CalendarLocale};
use crate::{
    bindings::Bindings,
    button::{
        Button, ButtonEvents, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
        ButtonVisualState, ControlColors,
    },
    theme::{Mode, Theme, Tokens, alpha},
};
pub use content::CalendarDayButtonContent;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynSlot, DynSlotHandle},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::TextWeight,
    var::{Dependency, StateCell},
};
use std::rc::Rc;

pub struct CalendarDayButtonProps<'a> {
    pub day: &'a StateCell<CalendarDay>,
    pub locale: Rc<dyn CalendarLocale>,
}

/// Refines the Calendar palette after resolving the date, range and native Button state.
/// Colors are recomputed when these inputs or a declared dependency changes.
pub trait CalendarDayButtonStyle: 'static {
    fn color_dependencies(&self) -> Vec<Dependency> {
        Vec::new()
    }

    fn colors(
        &self,
        day: CalendarDay,
        state: ButtonVisualState,
        base: ControlColors,
    ) -> ControlColors;
}

#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct CalendarDayButton {
    #[child]
    pub root: Button,
    #[child]
    #[opacity]
    content: DynSlot,
    #[default(false)]
    has_content: bool,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl CalendarDayButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.content
            .position(absolute())
            .inset(px(0.))
            .justify_content(justify_center())
            .align_items(align_center())
            .display(Display::None)
            .visible(false)
            .exclude_from_semantics();
        self.content.set_pointer_events(PointerEvents::None);
        self.content.interaction_handle().set_enabled(false);
        Ok(())
    }

    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let has_content = !self.content.is_empty();
        if self.has_content != has_content {
            self.has_content = has_content;
            self.root.label.visible(!has_content);
            self.content
                .display(if has_content {
                    Display::Flex
                } else {
                    Display::None
                })
                .visible(has_content);
        }
        Ok(())
    }

    /// Set custom visual contents while the native date button owns focus and activation.
    pub fn content(&self) -> DynSlotHandle {
        self.content.handle()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.bind(ctx, theme, props, events, &StateCell::default(), None)
    }

    pub fn configure_with_style(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
        style: impl CalendarDayButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.bind(
            ctx,
            theme,
            props,
            events,
            &StateCell::default(),
            Some(Rc::new(style)),
        )
    }

    pub(super) fn bind(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
        edges: &StateCell<(bool, bool)>,
        style: Option<Rc<dyn CalendarDayButtonStyle>>,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        let b = &self.bindings;
        let day = props.day.clone();
        let d = day.clone();
        let disabled = b.cell([day.dependency()], move || d.get_val().modifiers.disabled);
        let name = props
            .locale
            .day_label(day.get_val().date, day.get_val().modifiers);
        self.root.configure_with_style(
            ctx,
            theme,
            ButtonProps {
                accessible_name: Some(&name),
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: Some(disabled.as_state()),
                ..Default::default()
            },
            events,
            DayStyle {
                day: day.clone(),
                tokens: theme.tokens.clone(),
                style,
            },
        )?;
        let d = day.clone();
        let locale = props.locale.clone();
        self.root
            .root
            .accessible_name(&b.value([d.dependency()], move || {
                let day = d.get_val();
                locale.day_label(day.date, day.modifiers)
            }));
        let d = day.clone();
        self.root
            .label
            .text(b.value([d.dependency()], move || props.locale.day(d.get_val().date)))
            .font_size(14.0)
            .line_height(14.0)
            .weight(TextWeight::NORMAL)
            .visible(!self.has_content);
        let d = day.clone();
        self.content
            .surface_mut()
            .opacity(&b.cell([d.dependency()], move || {
                if d.get_val().modifiers.disabled {
                    0.5
                } else {
                    1.0
                }
            }));
        self.root.surface.border_widths(BorderWidths::all(0.0));
        let t = theme.tokens.clone();
        let d = day.clone();
        let edges = edges.clone();
        let radius = b.cell(
            [t.dependency(), d.dependency(), edges.dependency()],
            move || {
                let flags = d.get_val().modifiers;
                let radius = t.get_val().radius;
                let cell = radius * 0.8;
                let (first, last) = edges.get_val();
                if flags.range_start || flags.range_end {
                    BorderRadius::all(cell)
                } else if flags.range_middle {
                    BorderRadius {
                        top_left: if first { cell } else { 0. },
                        bottom_left: if first { cell } else { 0. },
                        top_right: if last { cell } else { 0. },
                        bottom_right: if last { cell } else { 0. },
                    }
                } else {
                    let mut result = BorderRadius::all(radius);
                    if flags.selected && first {
                        result.top_left = cell;
                        result.bottom_left = cell;
                    }
                    if flags.selected && last {
                        result.top_right = cell;
                        result.bottom_right = cell;
                    }
                    result
                }
            },
        );
        self.root.surface.border_radius(&radius);
        let r = radius.clone();
        self.root
            .ring
            .border_radius(&b.cell([r.dependency()], move || {
                crate::button_group::ring_radius(r.get_val())
            }));
        Ok(())
    }
}

struct DayStyle {
    day: StateCell<CalendarDay>,
    tokens: StateCell<Tokens>,
    style: Option<Rc<dyn CalendarDayButtonStyle>>,
}
impl ButtonStyle for DayStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        let mut dependencies = vec![self.day.dependency()];
        if let Some(style) = &self.style {
            dependencies.extend(style.color_dependencies());
        }
        dependencies
    }

    fn colors(&self, state: ButtonVisualState, mut color: ControlColors) -> ControlColors {
        let tokens = self.tokens.get_val();
        let day = self.day.get_val();
        let flags = day.modifiers;
        // The installed dark hover selector wins over the range and selected
        // data selectors. Preserve the already resolved Ghost hover palette.
        if !(state.hovered && !state.disabled && tokens.mode == Mode::Dark) {
            if flags.range_middle {
                color.background = tokens.muted;
                color.foreground = tokens.foreground;
            } else if flags.selected {
                color.background = tokens.primary;
                color.foreground = tokens.primary_foreground;
            } else if (flags.outside || flags.disabled) && !state.hovered {
                color.foreground = tokens.muted_foreground;
            }
        }
        if flags.focused && !state.disabled {
            color.ring = alpha(tokens.ring, 0.5);
        }
        self.style
            .as_ref()
            .map_or(color, |style| style.colors(day, state, color))
    }
}
