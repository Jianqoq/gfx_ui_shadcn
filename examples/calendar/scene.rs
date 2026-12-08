use super::Case;
use gfx_ui_shadcn::{
    button::{ButtonVisualState, ControlColors},
    calendar::*,
    direction::Direction,
    gfx_ui::{
        Brush, Color, Command as WindowCommand,
        build::{BuildContext, Widget},
        elements::{Rect, SvgDocument, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::State,
    },
};
use serde_json::{Value, json};
use std::{rc::Rc, sync::Mutex, time::Duration};

pub static READING: Mutex<Option<Value>> = Mutex::new(None);
static EVENTS: Mutex<Vec<Value>> = Mutex::new(Vec::new());

fn date(value: &str) -> CalendarDate {
    value.parse().unwrap()
}

fn authored_chevrons() -> anyhow::Result<CalendarChevrons> {
    const LEFT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M17 4 7 12l10 8Z" fill="#176ee5"/></svg>"##;
    const RIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="m7 4 10 8-10 8Z" fill="#cb2c49"/></svg>"##;
    const DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 7h16l-8 10Z" fill="#119753"/></svg>"##;
    Ok(CalendarChevrons {
        left: Some(SvgDocument::parse(LEFT, Color::BLACK)?),
        right: Some(SvgDocument::parse(RIGHT, Color::BLACK)?),
        down: Some(SvgDocument::parse(DOWN, Color::BLACK)?),
    })
}

struct PlanningCalendar;

impl CalendarArithmetic for PlanningCalendar {
    fn add_years(&self, date: CalendarDate, amount: i64) -> Option<CalendarDate> {
        // This comparison view jumps one two-year planning cycle at a time.
        GregorianCalendarArithmetic.add_years(date, amount.saturating_mul(2))
    }

    fn week_number(&self, date: CalendarDate, rules: CalendarWeekRules, iso: bool) -> u8 {
        // Distinguish planning week labels from the ordinary calendar week labels.
        GregorianCalendarArithmetic.week_number(date, rules, iso) + 100
    }
}

struct BillingCalendar;

impl CalendarArithmetic for BillingCalendar {
    fn today(&self, _: Option<&CalendarTimeZone>) -> CalendarDate {
        date("2025-11-04")
    }

    fn start_of_month(&self, date: CalendarDate) -> CalendarDate {
        let start = date.with().day(26).build().unwrap();
        if date < start {
            GregorianCalendarArithmetic
                .add_months(start, -1)
                .unwrap_or(CalendarDate::MIN)
        } else {
            start
        }
    }

    fn end_of_month(&self, date: CalendarDate) -> CalendarDate {
        self.add_months(self.start_of_month(date), 1)
            .map_or(CalendarDate::MAX, |next| self.add_days(next, -1))
    }

    fn date_in_month(&self, year: i16, month: i8) -> Option<CalendarDate> {
        CalendarDate::new(year, month, 26).ok()
    }
}

struct ReportingCalendar;

impl ReportingCalendar {
    fn index(date: CalendarDate) -> i64 {
        i64::from(date.year()) * 13 + i64::from(Self.month_number(date) - 1)
    }
}

impl CalendarArithmetic for ReportingCalendar {
    fn month_number(&self, date: CalendarDate) -> i8 {
        let offset = GregorianCalendarArithmetic.days_between(date.first_of_year(), date);
        (offset / 28 + 1).min(13) as i8
    }

    fn date_in_month(&self, year: i16, month: i8) -> Option<CalendarDate> {
        if !(1..=13).contains(&month) {
            return None;
        }
        let start = CalendarDate::new(year, 1, 1).ok()?;
        Some(self.add_days(start, (i64::from(month) - 1) * 28))
    }

    fn months_in_year(&self, date: CalendarDate) -> Vec<CalendarDate> {
        (1..=13)
            .filter_map(|month| self.date_in_month(date.year(), month))
            .collect()
    }

    fn start_of_month(&self, date: CalendarDate) -> CalendarDate {
        self.date_in_month(date.year(), self.month_number(date))
            .unwrap()
    }

    fn end_of_month(&self, date: CalendarDate) -> CalendarDate {
        let month = self.month_number(date);
        self.date_in_month(date.year(), month + 1)
            .map_or_else(|| date.last_of_year(), |next| self.add_days(next, -1))
    }

    fn add_months(&self, date: CalendarDate, amount: i64) -> Option<CalendarDate> {
        let index = Self::index(date).checked_add(amount)?;
        let year = i16::try_from(index.div_euclid(13)).ok()?;
        let month = index.rem_euclid(13) as i8 + 1;
        let first = self.date_in_month(year, month)?;
        let offset = self.days_between(self.start_of_month(date), date);
        Some(self.add_days(first, offset).min(self.end_of_month(first)))
    }

    fn months_between(&self, from: CalendarDate, to: CalendarDate) -> i64 {
        Self::index(to) - Self::index(from)
    }
}

struct ReportingLocale;

impl CalendarLocale for ReportingLocale {
    fn month(&self, date: CalendarDate, short: bool) -> String {
        let number = ReportingCalendar.month_number(date);
        if short {
            format!("P{number:02} {}", date.year())
        } else {
            format!("Period {number}")
        }
    }
}

struct HighlightDate;

fn authored_dropdown(month: bool) -> CalendarDropdownContent {
    CalendarDropdownContent::new::<Text, _>(move |text, _, date| {
        let labels = date.map_state(move |date| {
            if month {
                format!("Period {}", date.month())
            } else {
                format!("Reporting {}", date.year())
            }
        });
        let colors = date.map_state(move |date| {
            Brush::Solid(if !month {
                Color::rgba(36, 123, 236, 1.)
            } else if date.month() == 10 {
                Color::rgba(14, 146, 93, 1.)
            } else {
                Color::rgba(205, 59, 102, 1.)
            })
        });
        text.text(labels)
            .color(colors)
            .font_size(14.)
            .line_height(20.);
        Ok(())
    })
}

impl CalendarDayButtonStyle for HighlightDate {
    fn colors_with_modifiers(
        &self,
        day: CalendarDay,
        modifiers: CalendarDateModifiers<'_>,
        _: ButtonVisualState,
        mut base: ControlColors,
    ) -> ControlColors {
        if modifiers.contains("booked") {
            base.background = if day.modifiers.selected {
                Color::rgba(138, 31, 76, 1.)
            } else {
                Color::rgba(13, 82, 201, 1.)
            };
            base.foreground = Color::WHITE;
        }
        base
    }
}

#[component(hierarchy:root {calendar})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    calendar: Calendar,
}

impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
        let theme = case.theme();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let mut props = CalendarProps {
            today: Some(date("2025-10-15")),
            ..Default::default()
        };
        let mut initial = date("2025-10-15");
        let mut selected = CalendarSelection::None;
        match case.kind.as_str() {
            "custom-dropdown" => {
                props.mode = CalendarMode::Single { required: false };
                props.caption_layout = CalendarCaption::Dropdown;
                props.start_month = Some(date("2024-01-01"));
                props.end_month = Some(date("2026-12-31"));
                props.month_dropdown_content = Some(authored_dropdown(true));
                props.year_dropdown_content = Some(authored_dropdown(false));
            }
            "reporting-periods" => {
                props.mode = CalendarMode::Single { required: false };
                props.caption_layout = CalendarCaption::Dropdown;
                props.start_month = Some(date("2025-01-01"));
                props.end_month = Some(date("2026-12-31"));
                props.arithmetic = Rc::new(ReportingCalendar);
                props.locale = Rc::new(ReportingLocale);
            }
            "billing-periods" => {
                initial = date("2025-10-29");
                props.today = None;
                props.mode = CalendarMode::Range {
                    required: false,
                    min: 2,
                    max: Some(7),
                    exclude_disabled: false,
                };
                props.caption_layout = CalendarCaption::Dropdown;
                props.start_month = Some(date("2025-09-26"));
                props.end_month = Some(date("2026-12-29"));
                props.arithmetic = Rc::new(BillingCalendar);
            }
            "arithmetic" => {
                props.mode = CalendarMode::Single { required: false };
                props.show_week_number = true;
                props.arithmetic = Rc::new(PlanningCalendar);
            }
            "numerals-arab" | "numerals-deva" => {
                props.mode = CalendarMode::Single { required: false };
                props.caption_layout = CalendarCaption::Dropdown;
                props.start_month = Some(date("2024-05-01"));
                props.end_month = Some(date("2026-02-01"));
                props.show_week_number = true;
                props.numerals = if case.kind == "numerals-arab" {
                    CalendarNumerals::ArabicIndic
                } else {
                    CalendarNumerals::Devanagari
                };
            }
            "grid-actions" => {
                initial = date("2025-09-15");
                props.today = Some(initial);
                props.mode = CalendarMode::Single { required: false };
                props.number_of_months = 2;
            }
            "custom-passive" => {
                props.show_week_number = true;
                props.hidden.push(CalendarMatcher::Date(date("2025-10-09")));
                props.day_cell_content =
                    Some(CalendarDayCellContent::new::<Text, _>(|label, _, day| {
                        label
                            .text(day.map_state(|day| day.date.day().to_string()))
                            .color(Color::rgba(14, 146, 93, 1.))
                            .font_size(12.);
                        Ok(())
                    }));
                props.weekday_content = Some(CalendarWeekdayContent::new::<Text, _>(
                    |label, _, weekday| {
                        label
                            .text(
                                weekday
                                    .map_state(|day| format!("{day:?}").chars().take(2).collect()),
                            )
                            .color(Color::rgba(36, 123, 236, 1.))
                            .font_size(12.);
                        Ok(())
                    },
                ));
                props.week_number_header_content = Some(CalendarWeekNumberHeaderContent::new::<
                    Text,
                    _,
                >(|label, _, _| {
                    label
                        .text(String::from("Wk"))
                        .color(Color::rgba(205, 59, 102, 1.))
                        .font_size(12.);
                    Ok(())
                }));
            }
            "keys" => {
                use gfx_ui::input::ElementState;

                props.mode = CalendarMode::Single { required: false };
                self.root.on_keyboard_input(ctx, |event, modifiers| {
                    if event.event.state == ElementState::Pressed {
                        EVENTS.lock().unwrap().push(json!([
                            "parent-key",
                            format!("{:?}", event.event.logical_key),
                            modifiers.shift_key()
                        ]));
                    }
                    Ok(())
                });
            }
            "custom-caption-week" => {
                props.mode = CalendarMode::Single { required: false };
                props.show_week_number = true;
                props.caption_content =
                    Some(CalendarCaptionContent::new::<Text, _>(|label, _, month| {
                        label
                            .text(month.map_state(|month| format!("Month {}", month.month())))
                            .color(Color::rgba(36, 123, 236, 1.));
                        Ok(())
                    }));
                props.week_number_content = Some(CalendarWeekNumberContent::new::<Text, _>(
                    |label, _, week| {
                        label
                            .text(week.map_state(|week| {
                                week.map(|week| format!("W{}", week.number))
                                    .unwrap_or_default()
                            }))
                            .color(Color::rgba(205, 59, 102, 1.))
                            .font_size(12.);
                        Ok(())
                    },
                ));
            }
            "custom-days" => {
                props.mode = CalendarMode::Single { required: false };
                props.day_button_content =
                    Some(CalendarDayButtonContent::new::<Text, _>(|label, _, day| {
                        label
                            .text(day.map_state(|day| format!("{} *", day.date.day())))
                            .color(Color::rgba(14, 146, 93, 1.))
                            .font_size(12.)
                            .line_height(14.);
                        Ok(())
                    }));
            }
            "custom" => {
                props.mode = CalendarMode::Single { required: false };
                props.modifiers = CalendarModifiers::default()
                    .with("booked", [CalendarMatcher::Date(date("2025-10-20"))]);
                props.day_button_style = Some(Rc::new(HighlightDate));
            }
            "single" => {
                props.mode = CalendarMode::Single { required: false };
                selected = CalendarSelection::Single(date("2025-10-20"));
                props.disabled.push(CalendarMatcher::Weekdays(vec![
                    CalendarWeekday::Sunday,
                    CalendarWeekday::Saturday,
                ]));
                props.hidden.push(CalendarMatcher::Date(date("2025-10-09")));
            }
            "range" => {
                props.mode = CalendarMode::Range {
                    required: false,
                    min: 2,
                    max: Some(7),
                    exclude_disabled: true,
                };
                selected = CalendarSelection::Range(CalendarRange::complete(
                    date("2025-10-08"),
                    date("2025-10-12"),
                ));
                props.number_of_months = 2;
                props.week_rules = Some(CalendarWeekRules {
                    starts_on: CalendarWeekday::Monday,
                    first_week_contains: 4,
                });
                props.show_week_number = true;
                props.fixed_weeks = true;
                props
                    .disabled
                    .push(CalendarMatcher::Date(date("2025-10-15")));
            }
            "rtl" => {
                props.mode = CalendarMode::Multiple {
                    required: true,
                    min: Some(1),
                    max: Some(2),
                };
                initial = date("2026-01-15");
                props.today = Some(initial);
                selected = CalendarSelection::Multiple(vec![date("2026-01-13"), initial]);
                props.direction = Direction::Rtl;
                props.number_of_months = 2;
                props.reverse_months = true;
                props.iso_week = true;
                props.show_outside_days = false;
                props.auto_focus = true;
            }
            "dropdown" | "dropdown-wide" | "dropdown-rtl" | "custom-icons" | "custom-icons-rtl" => {
                props.mode = CalendarMode::Single { required: false };
                props.caption_layout = CalendarCaption::Dropdown;
                props.nav_layout = CalendarNavigationLayout::AfterCaption;
                props.start_month = Some(date("2024-05-01"));
                props.end_month = Some(date("2026-02-01"));
                if matches!(case.kind.as_str(), "dropdown-wide" | "dropdown-rtl") {
                    props.number_of_months = 2;
                }
                if matches!(case.kind.as_str(), "dropdown-rtl" | "custom-icons-rtl") {
                    props.direction = Direction::Rtl;
                }
                if case.kind.starts_with("custom-icons") {
                    props.chevrons = authored_chevrons()?;
                }
            }
            "motion-ltr" | "motion-rtl" | "motion-reduced" | "motion-focus" => {
                props.mode = CalendarMode::Single { required: false };
                props.animate = true;
                if case.kind == "motion-rtl" {
                    props.direction = Direction::Rtl;
                    props.number_of_months = 2;
                }
            }
            "static" | "custom-footer" => {
                initial = date("2025-09-15");
                props.nav_layout = CalendarNavigationLayout::AroundCaption;
                props.show_week_number = true;
                props.hide_weekdays = true;
                props.footer = Some("Exchange calendar".into());
            }
            _ => anyhow::bail!("Unknown Calendar case {}", case.kind),
        }
        let state = CalendarState::new(initial).with_selection(selected);
        let on_day_click = (case.kind == "grid-actions").then(|| -> CalendarDayHandler {
            Rc::new(|day| {
                EVENTS.lock().unwrap().push(json!([
                    "cell-activation",
                    day.date.to_string(),
                    day.display_month.to_string()
                ]));
                Ok(())
            })
        });
        let mut next = month_event("next");
        let on_day_key_down = (case.kind == "keys").then(|| -> CalendarDayKeyHandler {
            use gfx_ui::input::{Key, NamedKey};

            Rc::new(|day, modifiers, event| {
                if event.event.logical_key == Key::Named(NamedKey::Enter) {
                    event.prevent_keyboard_activation();
                }
                EVENTS.lock().unwrap().push(json!([
                    "key",
                    day.date.to_string(),
                    format!("{:?}", event.event.logical_key),
                    modifiers.shift_key(),
                    event.event.repeat,
                ]));
                Ok(())
            })
        });
        if case.kind == "custom-footer" {
            let text = State::new(String::from("Market closed"));
            let displayed = text.clone();
            let foreground = theme.tokens.get_val().foreground;
            let slot = self.calendar.footer_content();
            slot.set_with::<Text, _>(move |label, _| {
                label.text(&displayed).color(foreground);
                Ok(())
            })
            .map_err(anyhow::Error::new)?;
            let record = next;
            next = Rc::new(move |month| {
                text.set("Market open".into());
                record(month)
            });
            ctx.register_command(
                self.root.id(),
                &WindowCommand::new(
                    "calendar.clear-footer",
                    "Clear Calendar footer content",
                    move |_| {
                        slot.clear().map_err(anyhow::Error::new)?;
                        Ok(())
                    },
                ),
            )?;
        }
        self.calendar.configure(
            ctx,
            &theme,
            &state,
            props,
            CalendarEvents {
                on_select: Some(Rc::new(|selection, trigger| {
                    EVENTS.lock().unwrap().push(json!([
                        "select",
                        selection_value(selection),
                        trigger.date.to_string()
                    ]));
                    Ok(())
                })),
                on_month_change: Some(month_event("month")),
                on_previous: Some(month_event("previous")),
                on_next: Some(next),
                on_day_key_down,
                on_day_click,
                ..Default::default()
            },
        )?;
        self.calendar
            .root
            .position(absolute())
            .inset_top(px(20.))
            .inset_left(px(24.))
            .automation_id("calendar");
        let c = self.calendar.context();
        if case.kind == "grid-actions" {
            for (command, focus) in [
                ("calendar.focus-cell", true),
                ("calendar.select-cell", false),
            ] {
                let context = c.clone();
                ctx.register_command(
                    self.root.id(),
                    &WindowCommand::new(
                        command,
                        "Act on the date in the September grid",
                        move |_| {
                            let day = date("2025-10-01");
                            let displayed_month = date("2025-09-01");
                            let accepted = if focus {
                                context.focus_day_at(day, displayed_month)?
                            } else {
                                context.select_day_at(day, displayed_month)?
                            };
                            anyhow::ensure!(accepted, "Calendar rejected its displayed date");
                            Ok(())
                        },
                    ),
                )?;
            }
        }
        if case.kind.starts_with("motion-") {
            let calendar = self.calendar.id();
            ctx.register_command(
                self.root.id(),
                &WindowCommand::new(
                    "calendar.motion-inactive",
                    "Verify no month transition started",
                    move |event| {
                        let ctx = event.build_context()?;
                        ctx.motion_manager.update_animations()?;
                        for id in ctx.motion_manager.get_component_animations(&calendar) {
                            let state = ctx.motion_manager.get(id).unwrap().state();
                            anyhow::ensure!(
                                state == gfx_ui::motion::binding::BindingState::Pending,
                                "unexpected month animation {state:?}"
                            );
                        }
                        Ok(())
                    },
                ),
            )?;
            let advance = c.clone();
            let reduced = case.kind == "motion-reduced";
            ctx.register_command(
                self.root.id(),
                &WindowCommand::new(
                    "calendar.motion-midpoint",
                    "Go to and sample next month",
                    move |event| {
                        advance.next_month()?;
                        if !reduced {
                            let ctx = event.build_context()?;
                            ctx.motion_manager.update_animations()?;
                            let bindings = ctx.motion_manager.get_component_animations(&calendar);
                            anyhow::ensure!(bindings.len() == 1);
                            ctx.motion_manager.pause_animation(bindings[0]);
                            ctx.motion_manager
                                .seek_component_animations(&calendar, Duration::from_millis(150))?;
                            ctx.motion_manager.update_animations()?;
                        }
                        Ok(())
                    },
                ),
            )?;
            ctx.register_command(
                self.root.id(),
                &WindowCommand::new(
                    "calendar.motion-end",
                    "Finish the month transition",
                    move |event| {
                        let ctx = event.build_context()?;
                        for id in ctx.motion_manager.get_component_animations(&calendar) {
                            ctx.motion_manager.resume_animation(id);
                        }
                        ctx.motion_manager
                            .seek_component_animations(&calendar, Duration::from_millis(300))?;
                        ctx.motion_manager.update_animations()?;
                        Ok(())
                    },
                ),
            )?;
        }
        if case.kind == "single" {
            for (id, month) in [
                ("calendar.start-focus-test", "2026-02-01"),
                ("calendar.jump-focus-test", "2026-04-01"),
            ] {
                let c = c.clone();
                ctx.register_command(
                    self.root.id(),
                    &WindowCommand::new(id, "Set calendar month", move |_| {
                        c.go_to_month(date(month))?;
                        Ok(())
                    }),
                )?;
            }
        }
        ctx.register_command(
            self.root.id(),
            &WindowCommand::new("calendar.read", "Read Calendar", move |_| {
                let s = c.snapshot()?;
                let grid = c.grid()?;
                let mut cells = Vec::new();
                for (index, month) in grid.iter().enumerate() {
                    for day in month.weeks.iter().flat_map(|week| &week.days) {
                        if !day.modifiers.hidden {
                            cells.push(format!("month-{index}.cell-{}", day.date));
                        }
                    }
                }
                let slot = |day: CalendarDay| {
                    let index = s
                        .displayed_months
                        .iter()
                        .position(|month| *month == day.display_month)?;
                    Some(format!("month-{index}.day-{}", day.date))
                };
                READING.lock().unwrap().replace(json!({
                    "month":s.month.to_string(), "selected":selection_value(&s.selected),
                    "logicalFocus":s.focused_day.and_then(slot), "tab":s.tab_day.and_then(slot),
                    "events":&*EVENTS.lock().unwrap(),
                    "gridCellIds":cells,
                }));
                Ok(())
            }),
        )?;
        Ok(())
    }
}

fn month_event(event: &'static str) -> CalendarMonthHandler {
    Rc::new(move |month| {
        EVENTS
            .lock()
            .unwrap()
            .push(json!([event, month.to_string()]));
        Ok(())
    })
}
fn selection_value(selection: &CalendarSelection) -> Value {
    match selection {
        CalendarSelection::None => Value::Null,
        CalendarSelection::Single(day) => json!(day.to_string()),
        CalendarSelection::Multiple(days) => {
            json!(days.iter().map(ToString::to_string).collect::<Vec<_>>())
        }
        CalendarSelection::Range(range) => json!([
            range.from.map(|d| d.to_string()),
            range.to.map(|d| d.to_string())
        ]),
    }
}
