//! A physical grid slot keeps its layout identity while its civil date changes.
use super::{MonthView, cell_size, display};
use crate::calendar::{
    CalendarDay, CalendarDayButton, CalendarDayButtonProps, content::VisualSlot,
    day::AuthoredDayStyle,
};
use crate::{bindings::Bindings, button::ButtonEvents, theme::FONT_FAMILY};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    layout::StyleExt,
    lib::taffy::{Dimension, Display, LengthPercentageAuto},
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::{TextAlign, TextWeight, TextWrap},
};
use std::rc::Rc;

#[component(hierarchy:root {bridge button label custom},initialize:initialize)]
pub(super) struct DayCell {
    #[child]
    #[opacity]
    root: Rect,
    #[child]
    bridge: Rect,
    #[child]
    button: CalendarDayButton,
    #[child]
    label: Text,
    #[child]
    custom: VisualSlot,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl DayCell {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        view: &Rc<MonthView>,
        row: usize,
        column: usize,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let interactive = view.config.interactive();
        // A passive source cell is a blockified table cell. Block layout carries its
        // resolved flex width through the aspect ratio instead of sizing to the text line.
        let cell_display = if interactive {
            Display::Flex
        } else {
            Display::Block
        };
        let model = view.calendar.model()?;
        let month = view.month.clone();
        let v = view.clone();
        let slot = b.cell([month.dependency()], move || {
            let month = month.get_ref();
            let date = month.date?;
            let week = month.weeks.get(row)?;
            let day = *week.days.get(column)?;
            Some(v.config.slot(date, day, column, week.days.len()))
        });
        let present = slot.clone();
        self.root
            .flex_grow(1.)
            .flex_basis(px(0.))
            .min_width(px(0.))
            .min_height(px(0.))
            .aspect_ratio(Some(1.))
            .justify_content(justify_center())
            .align_items(align_center())
            .display(&b.cell([present.dependency()], move || {
                if present.get_val().is_some() {
                    cell_display
                } else {
                    Display::None
                }
            }))
            .semantic_role(SemanticRole::GridCell);
        if interactive {
            let m = view.month.clone();
            let style = view.theme.style.clone();
            let height = b.cell([m.dependency(), style.dependency()], move || {
                let days = m
                    .get_ref()
                    .weeks
                    .get(row)
                    .map_or(7, |week| week.days.len().max(1));
                Dimension::length(cell_size(style.get_val()) * 7. / days as f32)
            });
            self.root.height(&height);
        }
        let s = slot.clone();
        let show = b.cell([s.dependency()], move || {
            s.get_val().is_some_and(|slot| !slot.flags.hidden)
        });
        let s = slot.clone();
        self.root.opacity(&b.cell([s.dependency()], move || {
            if s.get_val().is_some_and(|slot| slot.flags.disabled) {
                0.5
            } else {
                1.
            }
        }));
        let metadata = self.root.semantics_handle();
        b.watch(show.as_state(), move |visible| {
            metadata.set_excluded(!visible)
        });

        let s = slot.clone();
        let m = model.clone();
        let fallback = view.config.today;
        let fallback_month = view.config.props.arithmetic.start_of_month(fallback);
        let frozen_selection = view.frozen_selection.clone();
        let day = b.cell(
            [
                s.dependency(),
                model.0.selected.dependency(),
                model.0.focused.dependency(),
            ],
            move || {
                s.get_val().map_or_else(
                    || CalendarDay {
                        date: fallback,
                        display_month: fallback_month,
                        modifiers: Default::default(),
                    },
                    |slot| {
                        if let Some(selection) = &frozen_selection {
                            let mut modifiers = slot.flags;
                            selection.apply(slot.key.date, &mut modifiers);
                            CalendarDay {
                                date: slot.key.date,
                                display_month: slot.key.month,
                                modifiers,
                            }
                        } else {
                            m.describe(slot)
                        }
                    },
                )
            },
        );
        let d = day.clone();
        self.root
            .semantic_selected(&b.cell([d.dependency()], move || d.get_val().modifiers.selected));
        let cell_semantics = self.root.semantics_handle();
        let prefix = format!("month-{}", view.index);
        let id = format!("{prefix}.cell");
        b.watch(slot.as_state(), move |slot| {
            if let Some(slot) = slot {
                cell_semantics.set_automation_id(format!("{id}-{}", slot.key.date));
            }
        });
        let d = day.clone();
        let tokens = view.theme.tokens.clone();
        self.root.color(
            b.value([d.dependency(), tokens.dependency(), show.dependency()], {
                let visible = show.clone();
                move || {
                    let flags = d.get_val().modifiers;
                    let filled =
                        visible.get_val() && (flags.today || flags.range_start || flags.range_end);
                    Brush::Solid(if filled {
                        tokens.get_val().muted
                    } else {
                        Color::TRANSPARENT
                    })
                }
            }),
        );
        let d = day.clone();
        let tokens = view.theme.tokens.clone();
        self.root
            .border_radius(&b.cell([d.dependency(), tokens.dependency()], move || {
                let radius = tokens.get_val().radius * 0.8;
                let flags = d.get_val().modifiers;
                if flags.today && flags.selected || flags.range_middle {
                    BorderRadius::default()
                } else if flags.range_end {
                    BorderRadius::right(radius)
                } else if flags.range_start {
                    BorderRadius::left(radius)
                } else {
                    BorderRadius::all(radius)
                }
            }));
        let d = day.clone();
        let visible = show.clone();
        let t = view.theme.tokens.clone();
        self.bridge
            .position(absolute())
            .inset_top(px(0.))
            .inset_bottom(px(0.))
            .width(px(16.))
            .color(b.value([t.dependency()], move || Brush::Solid(t.get_val().muted)))
            .visible(&b.cell([d.dependency(), visible.dependency()], move || {
                let flags = d.get_val().modifiers;
                visible.get_val()
                    && (flags.range_start || flags.range_end)
                    && !(flags.today && flags.selected)
            }))
            .exclude_from_semantics();
        self.bridge.interaction_handle().set_enabled(false);
        let d = day.clone();
        self.bridge.inset_left(&b.cell([d.dependency()], move || {
            if d.get_val().modifiers.range_end {
                LengthPercentageAuto::length(0.)
            } else {
                LengthPercentageAuto::auto()
            }
        }));
        let d = day.clone();
        self.bridge.inset_right(&b.cell([d.dependency()], move || {
            if d.get_val().modifiers.range_end {
                LengthPercentageAuto::auto()
            } else {
                LengthPercentageAuto::length(0.)
            }
        }));

        let ready = self.custom.ready.clone();
        let show_label = show.clone();
        self.label
            .display(display(!interactive))
            .visible(&b.cell([show.dependency(), ready.dependency()], move || {
                show_label.get_val() && !ready.get_val()
            }))
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .weight(TextWeight::NORMAL)
            .align(TextAlign::Center)
            .exclude_from_semantics();
        self.label.wrap(TextWrap::None);
        self.button
            .root
            .root
            .display(display(interactive))
            .visible(&show);
        let locale = view.config.props.locale.clone();
        if !interactive {
            if let Some(content) = &view.config.props.day_cell_content {
                self.custom.allowed = Some(show.as_state().clone());
                self.custom
                    .root
                    .position(absolute())
                    .inset(px(0.))
                    .justify_content(justify_center())
                    .align_items(align_center());
                content.install(&self.custom.root.handle(), day.as_state())?;
            }
            let loc = locale.clone();
            let d = day.clone();
            self.root
                .accessible_name(&b.value([d.dependency()], move || {
                    let day = d.get_val();
                    loc.gridcell_label(day.date, day.modifiers)
                }));
            let d = day.clone();
            self.label
                .text(b.value([d.dependency()], move || locale.day(d.get_val().date)));
            let d = day.clone();
            let t = view.theme.tokens.clone();
            self.label
                .color(b.value([d.dependency(), t.dependency()], move || {
                    let flags = d.get_val().modifiers;
                    Brush::Solid(if flags.outside || flags.disabled {
                        t.get_val().muted_foreground
                    } else {
                        t.get_val().foreground
                    })
                }));
            return Ok(());
        }
        let s = slot.clone();
        let edges = b.cell([s.dependency()], move || {
            s.get_val()
                .map_or((false, false), |slot| (slot.first, slot.last))
        });
        let s = slot.clone();
        let calendar = view.calendar.clone();
        let generation = view.config.generation;
        let events = if view.frozen_selection.is_some() {
            ButtonEvents::default()
        } else {
            ButtonEvents::new(move |_| {
                if let Some(slot) = s.get_val() {
                    calendar.model()?.activate(slot, generation)?;
                }
                Ok(())
            })
        };
        self.button.bind(
            ctx,
            &view.theme,
            CalendarDayButtonProps {
                day: day.as_state(),
                locale,
            },
            events,
            edges.as_state(),
            view.config
                .props
                .day_button_style
                .clone()
                .map(|palette| AuthoredDayStyle {
                    palette,
                    modifiers: view.config.props.modifiers.clone(),
                }),
        )?;
        if let Some(content) = &view.config.props.day_button_content {
            content.install(&self.button.content(), day.as_state())?;
        }
        self.button.root.root.width(pct(100.)).height(pct(100.));
        let button = &mut self.button.root.root;
        if view.frozen_selection.is_some() {
            button.interaction_handle().set_focus_target(false);
            return Ok(());
        }
        let semantics = button.semantics_handle();
        b.watch(slot.as_state(), move |slot| {
            if let Some(slot) = slot {
                semantics.set_automation_id(format!("{prefix}.day-{}", slot.key.date));
            }
        });
        let tab = model.0.tab.clone();
        let s = slot.clone();
        let is_tab_stop = b.cell([s.dependency(), tab.dependency()], move || {
            s.get_val()
                .is_some_and(|slot| tab.get_val() == Some(slot.key))
        });
        let handle = button.interaction_handle();
        b.watch(is_tab_stop.as_state(), move |stop| {
            handle.set_tab_stop(stop)
        });
        model.register_day(button.id(), slot.as_state().clone(), b);
        let c = view.calendar.clone();
        let s = slot.clone();
        let id = button.id();
        button.on_focused(ctx, move |_| {
            if let Some(slot) = s.get_val() {
                c.model()?.focus_day(id, slot, generation)?;
            }
            Ok(())
        });
        let c = view.calendar.clone();
        button.on_blurred(ctx, move |_| c.model()?.blur_day(id, generation));
        let s = slot.clone();
        let c = view.calendar.clone();
        button.on_keyboard_input(ctx, move |e, modifiers| {
            if let Some(slot) = s.get_val() {
                c.model()?.day_key(e, modifiers, slot, generation)?;
            }
            Ok(())
        });
        if let Some(enter) = view.config.events.on_day_enter.clone() {
            let value = day.clone();
            button.on_hovered(ctx, move |_| enter(value.get_val()));
        }
        if let Some(leave) = view.config.events.on_day_leave.clone() {
            let value = day.clone();
            button.on_hovered_out(ctx, move |_| leave(value.get_val()));
        }
        Ok(())
    }
}
