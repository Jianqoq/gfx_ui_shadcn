//! The date button keeps native Button activation while projecting calendar-specific paint.
use super::{
    CalendarDateModifiers, CalendarDay, CalendarLocale, CalendarModifiers, content::VisualSlot,
};
use crate::{
    bindings::Bindings,
    button::{
        Button, ButtonEvents, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
        ButtonVisualState, ControlColors,
    },
    theme::{Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynSlotHandle,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::TextWeight,
    var::{Dependency, StateCell},
};
use std::{cell::Cell, rc::Rc};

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
        _day: CalendarDay,
        _state: ButtonVisualState,
        base: ControlColors,
    ) -> ControlColors {
        base
    }

    fn colors_with_modifiers(
        &self,
        day: CalendarDay,
        _modifiers: CalendarDateModifiers<'_>,
        state: ButtonVisualState,
        base: ControlColors,
    ) -> ControlColors {
        self.colors(day, state, base)
    }
}

pub(super) struct AuthoredDayStyle {
    pub palette: Rc<dyn CalendarDayButtonStyle>,
    pub modifiers: CalendarModifiers,
}

struct AuthoredDayFocus {
    day: StateCell<CalendarDay>,
    requested: bool,
    pending: Rc<Cell<bool>>,
}

#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct CalendarDayButton {
    #[child]
    pub root: Button,
    #[child]
    content: VisualSlot,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    authored_focus: Option<AuthoredDayFocus>,
}

impl CalendarDayButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.content
            .root
            .position(absolute())
            .inset(px(0.))
            .justify_content(justify_center())
            .align_items(align_center());
        Ok(())
    }

    /// Set custom visual contents while the native date button owns focus and activation.
    pub fn content(&self) -> DynSlotHandle {
        self.content.root.handle()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.bind_standalone(ctx, theme, props, events, None)
    }

    pub fn configure_with_style(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
        style: impl CalendarDayButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.bind_standalone(
            ctx,
            theme,
            props,
            events,
            Some(AuthoredDayStyle {
                palette: Rc::new(style),
                modifiers: CalendarModifiers::default(),
            }),
        )
    }

    fn bind_standalone(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
        style: Option<AuthoredDayStyle>,
    ) -> gfx_ui::errors::Result<()> {
        let day = props.day.clone();
        self.bind(ctx, theme, props, events, &StateCell::default(), style)?;
        let requested = self
            .authored_focus
            .as_ref()
            .is_some_and(|prior| prior.requested && !prior.pending.get());
        let redraw = self.root.root.get_base().get_redraw_signal();
        self.bindings.watch(&day, move |_| redraw.set(true));
        self.authored_focus = Some(AuthoredDayFocus {
            day,
            requested,
            pending: Rc::default(),
        });
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(focus) = &mut self.authored_focus {
            let wants_focus = focus.day.get_val().modifiers.focused;
            let was_requested = std::mem::replace(&mut focus.requested, wants_focus);
            if wants_focus && !was_requested && !focus.pending.replace(true) {
                let source = focus.day.clone();
                let pending = focus.pending.clone();
                let id = self.root.root.id();
                // The standalone export implements DayPicker's focused modifier on its
                // real button. The Calendar grid installs its own roving-focus coordinator.
                self.root
                    .root
                    .on_layout_update_after_visible(ctx, move |event| {
                        pending.set(false);
                        if source.get_val().modifiers.focused {
                            event.request_focus(id);
                        }
                        Ok(())
                    });
            }
        }
        Ok(())
    }

    pub(super) fn bind(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CalendarDayButtonProps<'_>,
        events: ButtonEvents,
        edges: &StateCell<(bool, bool)>,
        style: Option<AuthoredDayStyle>,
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
        let ready = self.content.ready.clone();
        self.root
            .label
            .text(b.value([d.dependency()], move || props.locale.day(d.get_val().date)))
            .font_size(14.0)
            .line_height(14.0)
            .weight(TextWeight::NORMAL)
            .visible(&b.cell([ready.dependency()], move || !ready.get_val()));
        let d = day.clone();
        self.content
            .root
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
    style: Option<AuthoredDayStyle>,
}
impl ButtonStyle for DayStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        let mut dependencies = vec![self.day.dependency()];
        if let Some(style) = &self.style {
            dependencies.extend(style.palette.color_dependencies());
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
            } else if flags.selected || flags.range_start || flags.range_end {
                color.background = tokens.primary;
                color.foreground = tokens.primary_foreground;
            } else if (flags.outside || flags.disabled) && !state.hovered {
                color.foreground = tokens.muted_foreground;
            }
        }
        if flags.focused && !state.disabled {
            color.ring = alpha(tokens.ring, 0.5);
        }
        self.style.as_ref().map_or(color, |style| {
            style
                .palette
                .colors_with_modifiers(day, style.modifiers.on(day.date), state, color)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        calendar::{CalendarDate, CalendarDayModifiers},
        style::{Interaction, button_colors},
    };

    #[test]
    fn authored_range_endpoint_has_primary_paint_independent_of_single_selection() {
        let theme = Theme::default();
        let tokens = theme.tokens.get_val();
        let date = CalendarDate::new(2025, 10, 15).unwrap();
        let base = button_colors(
            tokens,
            ButtonVariant::Ghost,
            Interaction::default(),
            false,
            false,
        );
        let state = ButtonVisualState {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            mode: tokens.mode,
            hovered: false,
            pressed: false,
            focused: false,
            focus_visible: false,
            disabled: false,
            expanded: false,
            invalid: false,
        };
        for range_start in [true, false] {
            let style = DayStyle {
                day: StateCell::new(CalendarDay {
                    date,
                    display_month: date.first_of_month(),
                    modifiers: CalendarDayModifiers {
                        range_start,
                        range_end: !range_start,
                        ..Default::default()
                    },
                }),
                tokens: theme.tokens.clone(),
                style: None,
            };
            let endpoint = style.colors(state, base);
            assert_eq!(endpoint.background, tokens.primary);
            assert_eq!(endpoint.foreground, tokens.primary_foreground);
        }
    }
}
