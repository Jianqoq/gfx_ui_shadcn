use super::{
    dates::{self, Bounds},
    selection::select,
    *,
};
use crate::{test_frames::idle, theme::Theme};
use gfx_ui::{build::Widget, elements::Rect, macros::component, testing::with_build_context};
use std::{cell::RefCell, rc::Rc};

fn date(value: &str) -> CalendarDate {
    value.parse().unwrap()
}

#[component(hierarchy:root {inner})]
struct NestedSurface {
    #[child]
    root: Rect,
    #[child]
    inner: Rect,
}

impl CalendarSurface for NestedSurface {
    fn calendar_surface_mut(&mut self) -> &mut Rect {
        self.inner.as_mut()
    }
}

#[test]
fn authored_calendar_surface_must_be_the_native_root() {
    with_build_context(|ctx| {
        let error = CalendarRender::<NestedSurface>::build(ctx)
            .err()
            .expect("a nested Calendar surface must be rejected");
        assert!(
            error
                .to_string()
                .contains("CalendarRender requires a surface on the authored root")
        );
    });
}

#[test]
fn authored_month_and_grid_surfaces_must_be_their_native_roots() {
    with_build_context(|ctx| {
        let error = grid::MonthWidget::<NestedSurface>::build(ctx)
            .err()
            .expect("an authored month cannot expose a foreign surface");
        assert!(
            error
                .to_string()
                .contains("Calendar month and grid surfaces must be their native roots")
        );
    });
    with_build_context(|ctx| {
        let error = grid::MonthWidget::<Rect, NestedSurface>::build(ctx)
            .err()
            .expect("an authored grid cannot expose a foreign surface");
        assert!(
            error
                .to_string()
                .contains("Calendar month and grid surfaces must be their native roots")
        );
    });
}

#[test]
fn authored_week_surface_must_be_its_native_root() {
    with_build_context(|ctx| {
        let error = grid::WeekRow::<NestedSurface>::build(ctx)
            .err()
            .expect("an authored week cannot expose a foreign surface");
        assert!(
            error
                .to_string()
                .contains("Calendar week surface must be its native root")
        );
    });
}

#[test]
fn calendar_layout_style_runs_on_caption_controls_and_navigation_in_their_active_layout() {
    use CalendarLayoutPart::{
        MonthCaption, MonthDropdown, Months, Navigation, Next, Previous, Weekdays, Weeks,
        YearDropdown,
    };

    for (caption_layout, nav_layout, hide_navigation, expected) in [
        (
            CalendarCaption::Label,
            CalendarNavigationLayout::AroundCaption,
            false,
            &[Months, Previous, Next, MonthCaption, Weekdays, Weeks][..],
        ),
        (
            CalendarCaption::DropdownYears,
            CalendarNavigationLayout::AfterCaption,
            false,
            &[
                Months,
                MonthCaption,
                MonthDropdown,
                YearDropdown,
                Weekdays,
                Weeks,
                Previous,
                Next,
                Navigation,
            ],
        ),
        (
            CalendarCaption::Label,
            CalendarNavigationLayout::BeforeCaption,
            true,
            &[Months, MonthCaption, Weekdays, Weeks],
        ),
    ] {
        with_build_context(|ctx| {
            let routed = Rc::new(RefCell::new(Vec::new()));
            let record = routed.clone();
            let mut calendar = Calendar::build(ctx).unwrap();
            calendar
                .configure(
                    ctx,
                    &Theme::default(),
                    &CalendarState::new(date("2025-10-01")),
                    CalendarProps {
                        caption_layout,
                        nav_layout,
                        hide_navigation,
                        layout_style: Some(CalendarLayoutStyle::new(move |part, _, _| {
                            record.borrow_mut().push(part);
                            Ok(())
                        })),
                        ..Default::default()
                    },
                    CalendarEvents::default(),
                )
                .unwrap();
            idle(calendar.as_mut(), ctx, (880., 640.)).unwrap();
            let routed = routed.borrow();
            assert_eq!(routed.len(), expected.len(), "{routed:?}");
            for &part in expected {
                assert_eq!(
                    routed.iter().filter(|&&seen| seen == part).count(),
                    1,
                    "{routed:?}"
                );
            }
        });
    }
}

#[test]
fn named_date_modifiers_use_the_same_civil_day_in_both_displayed_months() {
    with_build_context(|ctx| {
        let mut calendar = Calendar::build(ctx).unwrap();
        let target = date("2025-11-01");
        let previous = date("2025-10-01");
        let configuration = CalendarModifiers::default()
            .with("booked", [CalendarMatcher::Date(target)])
            .with(
                "weekend",
                [CalendarMatcher::Weekdays(vec![CalendarWeekday::Saturday])],
            )
            .with("empty", []);
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(previous),
                CalendarProps {
                    number_of_months: 2,
                    modifiers: configuration,
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let cx = calendar.context();
        let names = cx.modifiers().unwrap();
        let outside = cx.day_at(target, previous).unwrap().unwrap();
        let inside = cx.day_at(target, target).unwrap().unwrap();
        assert!(outside.modifiers.outside);
        assert!(!inside.modifiers.outside);
        for day in [outside, inside] {
            let matched = names.on(day.date);
            assert!(matched.contains("booked"));
            assert!(matched.contains("weekend"));
            assert!(!matched.contains("empty"));
            assert_eq!(matched.names().collect::<Vec<_>>(), ["booked", "weekend"]);
        }
        assert!(names.on(date("2025-10-31")).names().next().is_none());
    });
}

#[test]
fn calendar_rejects_repeated_caption_month_values() {
    struct RepeatedMonth;

    impl CalendarArithmetic for RepeatedMonth {
        fn months_in_year(&self, date: CalendarDate) -> Vec<CalendarDate> {
            vec![date, date]
        }
    }

    with_build_context(|ctx| {
        let mut calendar = Calendar::build(ctx).unwrap();
        let result = calendar.configure(
            ctx,
            &Theme::default(),
            &CalendarState::new(date("2025-10-15")),
            CalendarProps {
                caption_layout: CalendarCaption::Dropdown,
                arithmetic: Rc::new(RepeatedMonth),
                ..Default::default()
            },
            CalendarEvents::default(),
        );
        let message = match result {
            Ok(()) => idle(calendar.as_mut(), ctx, (880., 640.))
                .unwrap_err()
                .to_string(),
            Err(err) => err.to_string(),
        };
        assert!(message.contains("repeated option values"), "{message}");
    });
}

#[test]
fn calendar_navigation_reports_live_bounded_targets_to_authored_controls() {
    with_build_context(|ctx| {
        let mut calendar = Calendar::build(ctx).unwrap();
        let context = calendar.context();
        let targets = context.navigation_targets().unwrap();
        assert_eq!(targets.get_val(), CalendarNavigationTargets::default());
        let september = date("2025-09-01");
        let october = date("2025-10-01");
        let november = date("2025-11-01");
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(october),
                CalendarProps {
                    hide_navigation: true,
                    start_month: Some(september),
                    end_month: Some(november),
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        assert_eq!(
            targets.get_val(),
            CalendarNavigationTargets {
                previous: Some(september),
                next: Some(november),
            }
        );
        assert!(context.next_month().unwrap());
        assert_eq!(
            targets.get_val(),
            CalendarNavigationTargets {
                previous: Some(october),
                next: None,
            }
        );
        assert!(!context.next_month().unwrap());
        assert!(context.previous_month().unwrap());
        assert!(context.previous_month().unwrap());
        assert_eq!(
            targets.get_val(),
            CalendarNavigationTargets {
                previous: None,
                next: Some(october),
            }
        );
        assert!(!context.previous_month().unwrap());
    });
}

#[test]
fn civil_grid_uses_monday_and_iso_week_numbers_at_the_year_boundary() {
    let p = CalendarProps {
        iso_week: true,
        fixed_weeks: true,
        ..Default::default()
    };
    let month = date("2026-01-01");
    let grid = dates::display(month, Bounds::default(), &p);
    assert_eq!(grid[0].weeks.len(), 6);
    assert_eq!(grid[0].weeks[0].number, 1);
    assert_eq!(grid[0].weeks[0].days[0], date("2025-12-29"));
    assert_eq!(grid[0].weeks[5].days[6], date("2026-02-08"));
}

#[test]
fn calendar_arithmetic_supplies_displayed_months_and_week_numbers() {
    struct AlternateMonths;
    impl CalendarArithmetic for AlternateMonths {
        fn add_months(&self, date: CalendarDate, amount: i64) -> Option<CalendarDate> {
            GregorianCalendarArithmetic.add_months(date, amount.saturating_mul(2))
        }

        fn week_number(&self, date: CalendarDate, rules: CalendarWeekRules, iso: bool) -> u8 {
            GregorianCalendarArithmetic.week_number(date, rules, iso) + 100
        }
    }
    let p = CalendarProps {
        arithmetic: Rc::new(AlternateMonths),
        number_of_months: 2,
        ..Default::default()
    };
    let month = date("2025-10-01");
    let grid = dates::display(month, Bounds::default(), &p);
    assert_eq!(grid[0].date, Some(month));
    assert_eq!(grid[0].weeks[0].number, 140);
    assert_eq!(grid[0].weeks[0].days[0], date("2025-09-28"));
    assert_eq!(grid[1].date, Some(date("2025-12-01")));
    let nav = CalendarNavigationTargets::new(month, Bounds::default(), &p);
    assert_eq!(nav.previous, Some(date("2025-08-01")));
    assert_eq!(nav.next, Some(date("2025-12-01")));
}

#[test]
fn calendar_arithmetic_limits_extreme_offsets_to_the_civil_range_and_grid_size() {
    let current = date("2025-10-01");
    let gregorian = GregorianCalendarArithmetic;
    assert_eq!(gregorian.add_days(current, i64::MIN), CalendarDate::MIN);
    assert_eq!(gregorian.add_weeks(current, i64::MAX), CalendarDate::MAX);
    assert_eq!(gregorian.add_months(current, i64::MAX), None);
    assert_eq!(gregorian.add_years(current, i64::MIN), None);

    struct OversizedDistance;
    impl CalendarArithmetic for OversizedDistance {
        fn days_between(&self, _: CalendarDate, _: CalendarDate) -> i64 {
            i64::MAX
        }
    }
    let p = CalendarProps {
        arithmetic: Rc::new(OversizedDistance),
        fixed_weeks: true,
        ..Default::default()
    };
    let grid = dates::display(current, Bounds::default(), &p);
    let last = grid[0].weeks.last().unwrap().days.last().copied();
    assert_eq!(last, Some(date("2025-11-01")));
}

#[test]
fn explicit_end_month_truncates_days_and_paged_navigation_keeps_callback_dates() {
    let p = CalendarProps {
        start_month: Some(date("2025-08-23")),
        end_month: Some(date("2025-10-14")),
        number_of_months: 2,
        paged_navigation: true,
        ..Default::default()
    };
    let bounds = Bounds::from_props(&p, date("2025-10-15"));
    let first = bounds.initial_month(date("2025-10-16"), &p);
    assert_eq!(first, date("2025-09-01"));
    let grid = dates::display(first, bounds, &p);
    assert_eq!(
        grid[1].weeks.last().unwrap().days.last(),
        Some(&date("2025-10-31"))
    );
    assert_eq!(grid[1].weeks.last().unwrap().days.len(), 6);
    let nav = CalendarNavigationTargets::new(first, bounds, &p);
    assert_eq!(nav.previous, Some(date("2025-07-01")));
    assert_eq!(
        bounds.month(nav.previous.unwrap(), p.arithmetic.as_ref()),
        date("2025-08-01")
    );
    assert_eq!(nav.next, None);
}

#[test]
fn civil_time_zone_today_is_independent_of_instant_and_daylight_saving() {
    let time: jiff::Timestamp = "2025-11-02T03:59:59Z".parse().unwrap();
    let eastern = CalendarTimeZone::get("America/New_York").unwrap();
    assert_eq!(time.to_zoned_datetime(eastern).date(), date("2025-11-01"));
    assert_eq!(
        time.to_zoned_datetime(CalendarTimeZone::UTC).date(),
        date("2025-11-02")
    );
    assert_eq!(dates::days(date("2024-02-28"), 1), date("2024-02-29"));
}

#[test]
fn range_min_max_and_excluded_days_restart_the_range_on_the_trigger() {
    let mode = CalendarMode::Range {
        required: false,
        min: 2,
        max: Some(7),
        exclude_disabled: true,
    };
    let a = date("2025-10-12");
    let b = date("2025-10-16");
    let c = date("2025-10-19");
    let disabled = [CalendarMatcher::Date(date("2025-10-15"))];
    let arithmetic = GregorianCalendarArithmetic;
    let selection = select(mode, &CalendarSelection::None, a, &disabled, &arithmetic).unwrap();
    assert_eq!(
        selection,
        CalendarSelection::Range(CalendarRange::starting(a))
    );
    let selection = select(mode, &selection, b, &disabled, &arithmetic).unwrap();
    assert_eq!(
        selection,
        CalendarSelection::Range(CalendarRange::starting(b))
    );
    let selection = select(mode, &selection, c, &disabled, &arithmetic).unwrap();
    assert_eq!(
        selection,
        CalendarSelection::Range(CalendarRange::complete(b, c))
    );
    assert_eq!(
        select(mode, &selection, date("2025-10-28"), &disabled, &arithmetic),
        Some(CalendarSelection::Range(CalendarRange::starting(date(
            "2025-10-28"
        ))))
    );
    let short = CalendarSelection::Range(CalendarRange::starting(b));
    assert_eq!(
        select(mode, &short, date("2025-10-17"), &disabled, &arithmetic),
        Some(CalendarSelection::Range(CalendarRange::starting(date(
            "2025-10-17"
        ))))
    );
}

#[test]
fn closed_form_matchers_agree_with_individual_days_on_ranges() {
    let monday = date("2025-10-13");
    let wednesday = date("2025-10-15");
    let friday = date("2025-10-17");
    let matchers = [
        CalendarMatcher::All,
        CalendarMatcher::Date(monday),
        CalendarMatcher::Dates(vec![monday, wednesday]),
        CalendarMatcher::Range(CalendarRange::complete(wednesday, friday)),
        CalendarMatcher::Before(wednesday),
        CalendarMatcher::After(wednesday),
        CalendarMatcher::Interval {
            after: monday,
            before: friday,
        },
        CalendarMatcher::Interval {
            after: friday,
            before: monday,
        },
        CalendarMatcher::Weekdays(vec![CalendarWeekday::Monday, CalendarWeekday::Friday]),
    ];
    let mode = CalendarMode::Range {
        required: false,
        min: 1,
        max: None,
        exclude_disabled: true,
    };
    for matcher in matchers {
        for start in -2..=6 {
            for nights in 1..=10 {
                let from = dates::days(monday, start);
                let to = dates::days(from, nights);
                let disabled =
                    (0..=nights).any(|offset| matcher.matches(dates::days(from, offset)));
                let actual = select(
                    mode,
                    &CalendarSelection::Range(CalendarRange::starting(from)),
                    to,
                    std::slice::from_ref(&matcher),
                    &GregorianCalendarArithmetic,
                )
                .unwrap();
                let expected = if disabled {
                    CalendarRange::starting(to)
                } else {
                    CalendarRange::complete(from, to)
                };
                assert_eq!(actual, CalendarSelection::Range(expected));
            }
        }
    }
}

#[test]
fn multiple_selection_resets_at_max_and_refuses_to_remove_at_min() {
    let mode = CalendarMode::Multiple {
        required: true,
        min: Some(1),
        max: Some(2),
    };
    let a = date("2026-01-13");
    let b = date("2026-01-15");
    let c = date("2026-01-14");
    let start = CalendarSelection::Multiple(vec![a, b]);
    let selection = select(mode, &start, c, &[], &GregorianCalendarArithmetic).unwrap();
    assert_eq!(selection, CalendarSelection::Multiple(vec![c]));
    assert_eq!(
        select(mode, &selection, c, &[], &GregorianCalendarArithmetic),
        None
    );
}

#[test]
fn calendar_uses_authored_today_and_month_boundaries_across_calendar_cells() {
    struct MonthStartsOn26;
    impl CalendarArithmetic for MonthStartsOn26 {
        fn today(&self, _: Option<&CalendarTimeZone>) -> CalendarDate {
            date("2025-11-04")
        }

        fn start_of_month(&self, day: CalendarDate) -> CalendarDate {
            let anchor = day.with().day(26).build().unwrap();
            if day < anchor {
                GregorianCalendarArithmetic
                    .add_months(anchor, -1)
                    .unwrap_or(CalendarDate::MIN)
            } else {
                anchor
            }
        }

        fn end_of_month(&self, day: CalendarDate) -> CalendarDate {
            GregorianCalendarArithmetic
                .add_months(self.start_of_month(day), 1)
                .map_or(CalendarDate::MAX, |next| dates::days(next, -1))
        }
    }
    with_build_context(|ctx| {
        let mut calendar = Calendar::build(ctx).unwrap();
        let theme = Theme::default();
        let props = CalendarProps {
            arithmetic: Rc::new(MonthStartsOn26),
            show_outside_days: true,
            ..Default::default()
        };
        let state = CalendarState::new(date("2025-10-29"));
        assert_eq!(state.month.get_val(), date("2025-10-01"));
        calendar
            .configure(
                ctx,
                &theme,
                &state,
                props.clone(),
                CalendarEvents::default(),
            )
            .unwrap();
        let context = calendar.context();
        let october = date("2025-10-26");
        let november = date("2025-11-26");
        assert_eq!(state.month.get_val(), october);
        let day = context
            .day_at(date("2025-11-04"), october)
            .unwrap()
            .unwrap();
        assert!(day.modifiers.today);
        assert!(!day.modifiers.outside);
        assert!(
            context
                .day_at(november, october)
                .unwrap()
                .unwrap()
                .modifiers
                .outside
        );
        assert!(context.go_to_month(date("2025-12-01")).unwrap());
        assert_eq!(state.month.get_val(), november);

        let default = CalendarState::default();
        calendar
            .configure(ctx, &theme, &default, props, CalendarEvents::default())
            .unwrap();
        assert_eq!(default.month.get_val(), october);
    });
}

#[test]
fn calendar_range_length_uses_the_authored_calendar_distance() {
    struct ClosedMarketWeekend;
    impl CalendarArithmetic for ClosedMarketWeekend {
        fn days_between(&self, from: CalendarDate, to: CalendarDate) -> i64 {
            let span = dates::days_between(from, to);
            (1..=span)
                .filter(|offset| {
                    !matches!(
                        dates::days(from, *offset).weekday(),
                        CalendarWeekday::Saturday | CalendarWeekday::Sunday
                    )
                })
                .count() as i64
        }
    }
    let mode = CalendarMode::Range {
        required: false,
        min: 2,
        max: Some(2),
        exclude_disabled: false,
    };
    let friday = date("2025-10-17");
    let monday = date("2025-10-20");
    let tuesday = date("2025-10-21");
    let state = CalendarSelection::Range(CalendarRange::starting(friday));
    assert_eq!(
        select(mode, &state, monday, &[], &ClosedMarketWeekend),
        Some(CalendarSelection::Range(CalendarRange::starting(monday)))
    );
    assert_eq!(
        select(mode, &state, tuesday, &[], &ClosedMarketWeekend),
        Some(CalendarSelection::Range(CalendarRange::complete(
            friday, tuesday
        )))
    );
}

#[test]
fn controlled_sources_require_the_caller_to_publish_and_do_not_rebuild_day_nodes() {
    with_build_context(|ctx| {
        let authored_month = StateCell::new(date("2025-10-01"));
        let authored_selection = State::new(CalendarSelection::Single(date("2025-10-20")));
        let state = CalendarState::default()
            .controlled_month(authored_month.clone())
            .controlled_selection(authored_selection.clone());
        let props = CalendarProps {
            mode: CalendarMode::Single { required: false },
            today: Some(date("2025-10-15")),
            hidden: vec![CalendarMatcher::Date(date("2025-10-09"))],
            disabled: vec![CalendarMatcher::Date(date("2025-10-22"))],
            ..Default::default()
        };
        let proposed = Rc::new(RefCell::new(Vec::new()));
        let received = proposed.clone();
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &state,
                props,
                CalendarEvents {
                    on_select: Some(Rc::new(move |selection, _| {
                        received.borrow_mut().push(selection.clone());
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        idle(calendar.as_mut(), ctx, (880., 640.)).unwrap();
        let c = calendar.context();
        assert_eq!(
            c.snapshot().unwrap().tab_day.unwrap().date,
            date("2025-10-20")
        );
        assert!(!c.select_date(date("2025-10-09")).unwrap());
        assert!(!c.select_date(date("2025-10-22")).unwrap());
        assert!(c.select_date(date("2025-10-21")).unwrap());
        assert_eq!(
            *proposed.borrow(),
            [CalendarSelection::Single(date("2025-10-21"))]
        );
        assert_eq!(
            c.snapshot().unwrap().selected,
            CalendarSelection::Single(date("2025-10-20"))
        );
        assert!(c.next_month().unwrap());
        assert_eq!(c.snapshot().unwrap().month, date("2025-10-01"));
        let model = c.model().unwrap();
        let mut before: Vec<_> = model.day_nodes();
        before.sort_unstable_by_key(|id| format!("{id:?}"));
        authored_selection.set(CalendarSelection::Single(date("2025-11-18")));
        authored_month.set(date("2025-11-01"));
        idle(calendar.as_mut(), ctx, (880., 640.)).unwrap();
        let mut after = model.day_nodes();
        after.sort_unstable_by_key(|id| format!("{id:?}"));
        assert_eq!(before.len(), 42);
        assert_eq!(before, after);
        assert_eq!(
            c.snapshot().unwrap().tab_day.unwrap().date,
            date("2025-11-18")
        );
    });
}

#[test]
fn invalid_configuration_keeps_the_existing_calendar_and_context() {
    with_build_context(|ctx| {
        let state = CalendarState::new(date("2025-10-01"));
        let theme = Theme::default();
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &theme,
                &state,
                CalendarProps::default(),
                CalendarEvents::default(),
            )
            .unwrap();
        let context = calendar.context();
        assert!(
            calendar
                .configure(
                    ctx,
                    &theme,
                    &state,
                    CalendarProps {
                        number_of_months: 0,
                        ..Default::default()
                    },
                    CalendarEvents::default()
                )
                .is_err()
        );
        assert_eq!(context.snapshot().unwrap().month, date("2025-10-01"));
    });
}

#[test]
fn initial_viewport_and_resize_change_month_flow_without_exposing_empty_weeks() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = CalendarState::default();
        let props = CalendarProps {
            mode: CalendarMode::Single { required: false },
            number_of_months: 2,
            today: Some(date("2025-10-15")),
            ..Default::default()
        };
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(ctx, &theme, &state, props, CalendarEvents::default())
            .unwrap();
        let narrow = idle(calendar.as_mut(), ctx, (680., 640.)).unwrap();
        let first = narrow.unique_node_by_automation_id("month-0.grid").unwrap();
        let second = narrow.unique_node_by_automation_id("month-1.grid").unwrap();
        assert_eq!(first.name.as_deref(), Some("October 2025"));
        assert_eq!(second.name.as_deref(), Some("November 2025"));
        assert_eq!(first.bounds.x, second.bounds.x);
        assert!(second.bounds.y > first.bounds.y);
        assert!(
            narrow
                .unique_node_by_automation_id("month-0.week-5")
                .is_none()
        );
        assert!(
            narrow
                .unique_node_by_automation_id("calendar-footer")
                .is_none()
        );

        let wide = idle(calendar.as_mut(), ctx, (880., 640.)).unwrap();
        let first = wide.unique_node_by_automation_id("month-0.grid").unwrap();
        let second = wide.unique_node_by_automation_id("month-1.grid").unwrap();
        assert_eq!(first.bounds.y, second.bounds.y);
        assert!(second.bounds.x > first.bounds.x);
    });
}

#[test]
fn static_dates_remain_square_when_a_new_caption_changes_the_grid_width() {
    use crate::{
        style::Style,
        theme::{FONT_INTER, Mode},
    };

    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut calendar = Calendar::build(ctx).unwrap();
            calendar
                .configure(
                    ctx,
                    &Theme::new(Mode::Light, style),
                    &CalendarState::new(date("2025-09-15")),
                    CalendarProps {
                        today: Some(date("2025-10-15")),
                        nav_layout: CalendarNavigationLayout::AroundCaption,
                        show_week_number: true,
                        hide_weekdays: true,
                        ..Default::default()
                    },
                    CalendarEvents::default(),
                )
                .unwrap();
            let viewport = (880., 640.);
            let september = idle(calendar.as_mut(), ctx, viewport).unwrap();
            let initial = september
                .unique_node_by_automation_id("month-0.cell-2025-09-05")
                .unwrap()
                .bounds;
            calendar.context().go_to_month(date("2025-10-01")).unwrap();
            let october = idle(calendar.as_mut(), ctx, viewport).unwrap();
            let changed = october
                .unique_node_by_automation_id("month-0.cell-2025-10-31")
                .unwrap()
                .bounds;
            assert!(changed.width < initial.width && changed.width < 19.0);
            for bounds in [initial, changed] {
                assert!(
                    (bounds.width - bounds.height).abs() < 0.03,
                    "{style:?}: {bounds:?}"
                );
            }
        });
    }
}

#[test]
fn month_motion_keeps_outgoing_dates_out_of_semantics_and_respects_direction() {
    use gfx_ui::motion::MotionPolicy;
    use std::{cell::Cell, time::Duration};

    for (direction, sign) in [(Direction::Ltr, 1.0), (Direction::Rtl, -1.0)] {
        with_build_context(|ctx| {
            let theme = Theme::default();
            let mut calendar = Calendar::build(ctx).unwrap();
            let state = CalendarState::new(date("2025-10-15"));
            let styled_weeks = Rc::new(Cell::new(0));
            let styled = styled_weeks.clone();
            calendar
                .configure(
                    ctx,
                    &theme,
                    &state,
                    CalendarProps {
                        mode: CalendarMode::Single { required: false },
                        today: Some(date("2025-10-15")),
                        animate: true,
                        layout_style: Some(CalendarLayoutStyle::new(move |part, _, _| {
                            if part == CalendarLayoutPart::Weeks {
                                styled.set(styled.get() + 1);
                            }
                            Ok(())
                        })),
                        direction,
                        ..Default::default()
                    },
                    CalendarEvents::default(),
                )
                .unwrap();
            let viewport = (880., 640.);
            idle(calendar.as_mut(), ctx, viewport).unwrap();
            assert_eq!(styled_weeks.get(), 1);
            calendar.context().next_month().unwrap();
            ctx.motion_manager.update_animations().unwrap();
            for id in ctx.motion_manager.get_component_animations(&calendar.id()) {
                ctx.motion_manager.pause_animation(id);
            }
            ctx.motion_manager
                .seek_component_animations(&calendar.id(), Duration::from_millis(150))
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            let middle = idle(calendar.as_mut(), ctx, viewport).unwrap();
            assert_eq!(styled_weeks.get(), 2);
            assert!(
                middle
                    .unique_node_by_automation_id("month-0.day-2025-10-15")
                    .is_none()
            );

            theme.motion.set(MotionPolicy::Instant);
            let settled = idle(calendar.as_mut(), ctx, viewport).unwrap();
            let id = "month-0.day-2025-11-12";
            let during = middle.unique_node_by_automation_id(id).unwrap().bounds;
            let after = settled.unique_node_by_automation_id(id).unwrap().bounds;
            let grid = settled
                .unique_node_by_automation_id("month-0.grid")
                .unwrap()
                .bounds;
            // Chromium's midpoint uses 77.5561% eased progress, leaving 22.4439% of
            // the entering offset. The native transform keeps its subpixel position.
            assert!(
                (during.x - after.x - sign * grid.width * 0.224_439).abs() < 0.1,
                "{direction:?}: moving x {}, settled x {}, grid width {}",
                during.x,
                after.x,
                grid.width,
            );
            let before = middle.unique_node_by_automation_id("next").unwrap().bounds;
            let after = settled.unique_node_by_automation_id("next").unwrap().bounds;
            assert_eq!(before, after);
        });
    }
}

#[test]
fn month_and_footer_publish_readable_status_without_taking_focus() {
    use gfx_ui::semantics::{AutomationNodeId, AutomationSnapshot, SemanticRole};

    fn check_status(
        snapshot: &AutomationSnapshot,
        month_name: &str,
        footer_name: Option<&str>,
    ) -> AutomationNodeId {
        let caption = snapshot
            .unique_node_by_automation_id("month-0.caption")
            .unwrap();
        let mut months = snapshot.nodes.iter().filter(|node| {
            node.visible && node.role == SemanticRole::Status && node.parent == Some(caption.id)
        });
        let month = months.next().unwrap();
        assert!(months.next().is_none());
        assert_eq!(month.name.as_deref(), Some(month_name));
        assert!(!month.focusable && !month.invokable);
        let footer = snapshot.unique_node_by_automation_id("calendar-footer");
        assert_eq!(footer.and_then(|node| node.name.as_deref()), footer_name);
        if let Some(footer) = footer {
            assert_eq!(footer.role, SemanticRole::Status);
            assert!(!footer.focusable && !footer.invokable);
        }
        month.id
    }

    for layout in [CalendarCaption::Label, CalendarCaption::Dropdown] {
        with_build_context(|ctx| {
            let mut calendar = Calendar::build(ctx).unwrap();
            let theme = Theme::default();
            let state = CalendarState::new(date("2025-10-15"));
            let mut props = CalendarProps {
                today: Some(date("2025-10-15")),
                caption_layout: layout,
                footer: Some("Exchange calendar".into()),
                ..Default::default()
            };
            calendar
                .configure(
                    ctx,
                    &theme,
                    &state,
                    props.clone(),
                    CalendarEvents::default(),
                )
                .unwrap();
            let size = (880., 640.);
            let initial = idle(calendar.as_mut(), ctx, size).unwrap();
            let month = check_status(&initial, "October 2025", Some("Exchange calendar"));

            calendar.context().go_to_month(date("2025-11-01")).unwrap();
            let next = idle(calendar.as_mut(), ctx, size).unwrap();
            assert_eq!(
                check_status(&next, "November 2025", Some("Exchange calendar")),
                month
            );

            props.footer = None;
            calendar
                .configure(ctx, &theme, &state, props, CalendarEvents::default())
                .unwrap();
            let reset = idle(calendar.as_mut(), ctx, size).unwrap();
            check_status(&reset, "November 2025", None);
        });
    }
}

#[test]
fn authored_date_colors_follow_retained_days_and_never_change_selection_rules() {
    use crate::button::{ButtonVisualState, ControlColors};
    use gfx_ui::{Color, motion::MotionPolicy, var::Dependency};

    #[derive(Clone)]
    struct DatesStyle {
        target: CalendarDate,
        tint: StateCell<Color>,
        seen: Rc<RefCell<Vec<(CalendarDay, Color, Color)>>>,
    }
    impl CalendarDayButtonStyle for DatesStyle {
        fn color_dependencies(&self) -> Vec<Dependency> {
            vec![self.tint.dependency()]
        }

        fn colors(
            &self,
            day: CalendarDay,
            _: ButtonVisualState,
            mut base: ControlColors,
        ) -> ControlColors {
            if day.date == self.target {
                let tint = self.tint.get_val();
                self.seen.borrow_mut().push((day, base.background, tint));
                base.background = tint;
            }
            base
        }
    }

    with_build_context(|ctx| {
        let target = date("2025-10-20");
        let blocked = date("2025-10-22");
        let style = DatesStyle {
            target,
            tint: StateCell::new(Color::BLACK),
            seen: Rc::new(RefCell::new(Vec::new())),
        };
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = CalendarState::new(date("2025-10-01"))
            .with_selection(CalendarSelection::Single(target));
        let mut props = CalendarProps {
            mode: CalendarMode::Single { required: false },
            today: Some(date("2025-10-15")),
            disabled: vec![CalendarMatcher::Date(blocked)],
            day_button_style: Some(Rc::new(style.clone())),
            ..Default::default()
        };
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &theme,
                &state,
                props.clone(),
                CalendarEvents::default(),
            )
            .unwrap();
        let size = (880., 640.);
        let id = "month-0.day-2025-10-20";
        let initial = idle(calendar.as_mut(), ctx, size).unwrap();
        let initial = initial.unique_node_by_automation_id(id).unwrap();
        let (day, base, tint) = *style.seen.borrow().last().unwrap();
        assert!(day.modifiers.selected);
        assert_eq!(base, theme.tokens.get_val().primary);
        assert_eq!(tint, Color::BLACK);

        style.tint.set(Color::WHITE);
        let recolored = idle(calendar.as_mut(), ctx, size).unwrap();
        let recolored = recolored.unique_node_by_automation_id(id).unwrap();
        assert_eq!(recolored.id, initial.id);
        assert_eq!(recolored.bounds, initial.bounds);
        assert_eq!(style.seen.borrow().last().unwrap().2, Color::WHITE);

        let context = calendar.context();
        assert!(!context.select_date(blocked).unwrap());
        assert!(context.select_date(target).unwrap());
        idle(calendar.as_mut(), ctx, size).unwrap();
        let (day, base, _) = *style.seen.borrow().last().unwrap();
        assert!(!day.modifiers.selected);
        assert_ne!(base, theme.tokens.get_val().primary);

        props.day_button_style = None;
        calendar
            .configure(ctx, &theme, &state, props, CalendarEvents::default())
            .unwrap();
        idle(calendar.as_mut(), ctx, size).unwrap();
        let retired = style.seen.borrow().len();
        style.tint.set(Color::BLACK);
        idle(calendar.as_mut(), ctx, size).unwrap();
        assert_eq!(style.seen.borrow().len(), retired);
    });
}

#[test]
fn native_footer_content_publishes_live_text_and_restores_the_text_fallback_after_clear() {
    use gfx_ui::{elements::Text, semantics::SemanticRole, var::State};

    with_build_context(|ctx| {
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(date("2025-10-01")),
                CalendarProps {
                    footer: Some("Exchange calendar".into()),
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let size = (880., 640.);
        let fallback = idle(calendar.as_mut(), ctx, size).unwrap();
        let fallback = fallback
            .unique_node_by_automation_id("calendar-footer")
            .unwrap();
        assert_eq!(fallback.name.as_deref(), Some("Exchange calendar"));
        let footer = calendar.footer_content();
        let text = State::new(String::from("Market closed"));
        let displayed = text.clone();
        footer
            .set_with::<Text, _>(move |label, _| {
                label.text(&displayed);
                Ok(())
            })
            .unwrap();
        let authored_snapshot = idle(calendar.as_mut(), ctx, size).unwrap();
        let authored = authored_snapshot
            .unique_node_by_automation_id("calendar-footer")
            .unwrap();
        assert_ne!(authored.id, fallback.id);
        assert_eq!(authored.role, SemanticRole::Status);
        assert!(!authored.focusable);
        let [text_id] = authored.children.as_slice() else {
            panic!("Calendar footer should expose the authored text child");
        };
        assert_eq!(
            authored_snapshot.node(*text_id).unwrap().name.as_deref(),
            Some("Market closed")
        );

        text.set("Market open".into());
        let updated_snapshot = idle(calendar.as_mut(), ctx, size).unwrap();
        let updated = updated_snapshot
            .unique_node_by_automation_id("calendar-footer")
            .unwrap();
        assert_eq!(updated.id, authored.id);
        assert_eq!(updated.children.as_slice(), [*text_id]);
        assert_eq!(
            updated_snapshot.node(*text_id).unwrap().name.as_deref(),
            Some("Market open")
        );

        footer.clear().unwrap();
        let restored = idle(calendar.as_mut(), ctx, size).unwrap();
        let restored = restored
            .unique_node_by_automation_id("calendar-footer")
            .unwrap();
        assert_eq!(restored.id, fallback.id);
        assert_eq!(restored.name.as_deref(), Some("Exchange calendar"));
    });
}

#[test]
fn authored_date_button_content_follows_retained_dates_and_preserves_the_button_owner() {
    use gfx_ui::elements::Text;

    with_build_context(|ctx| {
        let observed = Rc::new(RefCell::new(Vec::new()));
        let slots = observed.clone();
        let content = CalendarDayButtonContent::new::<Text, _>(move |text, _, day| {
            text.text(day.map_state(|day| format!("Day {}", day.date.day())));
            slots.borrow_mut().push(day);
            Ok(())
        });
        let initial_month = date("2025-10-01");
        let target = date("2025-10-20");
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(initial_month),
                CalendarProps {
                    mode: CalendarMode::Single { required: false },
                    today: Some(target),
                    day_button_content: Some(content),
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let size = (880., 640.);
        let initial = idle(calendar.as_mut(), ctx, size).unwrap();
        let button = initial
            .unique_node_by_automation_id("month-0.day-2025-10-20")
            .unwrap();
        assert!(button.focusable && button.invokable);
        assert!(
            initial
                .nodes
                .iter()
                .all(|node| node.name.as_deref() != Some("Day 20"))
        );
        let factory_calls = observed.borrow().len();
        let slot = observed
            .borrow()
            .iter()
            .find(|slot| slot.get_val().date == target)
            .unwrap()
            .clone();
        let context = calendar.context();
        assert!(context.select_date(target).unwrap());
        let selected = idle(calendar.as_mut(), ctx, size).unwrap();
        assert!(slot.get_val().modifiers.selected);
        assert_eq!(
            selected
                .unique_node_by_automation_id("month-0.day-2025-10-20")
                .unwrap()
                .id,
            button.id
        );

        context.next_month().unwrap();
        idle(calendar.as_mut(), ctx, size).unwrap();
        assert_eq!(observed.borrow().len(), factory_calls);
        assert_eq!(slot.get_val().display_month, date("2025-11-01"));
        assert_ne!(slot.get_val().date, target);
    });
}

#[test]
fn authored_caption_and_week_number_track_the_live_month_and_keep_their_names() {
    use gfx_ui::{elements::Text, semantics::SemanticRole};

    with_build_context(|ctx| {
        let months = Rc::new(RefCell::new(Vec::new()));
        let weeks = Rc::new(RefCell::new(Vec::new()));
        let month_sources = months.clone();
        let week_sources = weeks.clone();
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(date("2025-10-01")),
                CalendarProps {
                    show_week_number: true,
                    caption_content: Some(CalendarCaptionContent::new::<Text, _>(
                        move |label, _, month| {
                            label.text(month.map_state(|month| format!("Month {}", month.month())));
                            month_sources.borrow_mut().push(month);
                            Ok(())
                        },
                    )),
                    week_number_content: Some(CalendarWeekNumberContent::new::<Text, _>(
                        move |label, _, week| {
                            label.text(week.map_state(|week| {
                                week.map(|w| format!("W{}", w.number)).unwrap_or_default()
                            }));
                            week_sources.borrow_mut().push(week);
                            Ok(())
                        },
                    )),
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let size = (880., 640.);
        let before = idle(calendar.as_mut(), ctx, size).unwrap();
        let header_id = "month-0.week-0.number";
        let header = before.unique_node_by_automation_id(header_id).unwrap();
        assert_eq!(header.role, SemanticRole::RowHeader);
        assert!(header.name.as_deref().unwrap().starts_with("Week "));
        assert!(
            before.nodes.iter().any(
                |n| n.role == SemanticRole::Status && n.name.as_deref() == Some("October 2025")
            )
        );
        let month = months.borrow()[0].clone();
        let week = weeks
            .borrow()
            .iter()
            .find(|source| {
                source
                    .get_val()
                    .is_some_and(|week| week.first == date("2025-09-28"))
            })
            .unwrap()
            .clone();
        let count = weeks.borrow().len();

        calendar.context().next_month().unwrap();
        let after = idle(calendar.as_mut(), ctx, size).unwrap();
        assert_eq!(months.borrow().len(), 1);
        assert_eq!(weeks.borrow().len(), count);
        assert_eq!(month.get_val(), date("2025-11-01"));
        let updated = week.get_val().unwrap();
        assert_eq!(updated.first, date("2025-10-26"));
        assert_eq!(updated.last, date("2025-11-01"));
        let header_after = after.unique_node_by_automation_id(header_id).unwrap();
        assert_eq!(header_after.id, header.id);
        assert_eq!(
            header_after.name.as_deref(),
            Some(format!("Week {}", updated.number).as_str())
        );
        assert!(
            after
                .nodes
                .iter()
                .any(|n| n.role == SemanticRole::Status
                    && n.name.as_deref() == Some("November 2025"))
        );
    });
}

#[test]
fn authored_passive_dates_and_headings_keep_their_native_grid_semantics() {
    use gfx_ui::{elements::Text, semantics::SemanticRole};

    with_build_context(|ctx| {
        let observed = Rc::new(RefCell::new(Vec::new()));
        let days = observed.clone();
        let headings = Rc::new(RefCell::new(Vec::new()));
        let weekdays = headings.clone();
        let mut calendar = Calendar::build(ctx).unwrap();
        let old_month = date("2025-10-01");
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(old_month),
                CalendarProps {
                    show_week_number: true,
                    hidden: vec![CalendarMatcher::Date(date("2025-10-09"))],
                    day_cell_content: Some(CalendarDayCellContent::new::<Text, _>(
                        move |label, _, day| {
                            label.text(day.map_state(|day| format!("Marker {}", day.date.day())));
                            days.borrow_mut().push(day);
                            Ok(())
                        },
                    )),
                    weekday_content: Some(CalendarWeekdayContent::new::<Text, _>(
                        move |label, _, day| {
                            label.text(format!("Alternate {:?}", day.get_val()));
                            weekdays.borrow_mut().push(day.get_val());
                            Ok(())
                        },
                    )),
                    week_number_header_content: Some(
                        CalendarWeekNumberHeaderContent::new::<Text, _>(|label, _, value| {
                            assert_eq!(value.get_val(), CalendarLabel::WeekNumber);
                            label.text(String::from("Week index"));
                            Ok(())
                        }),
                    ),
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let size = (880., 640.);
        let initial = idle(calendar.as_mut(), ctx, size).unwrap();
        let heading = initial
            .unique_node_by_automation_id("month-0.weekday-1")
            .unwrap();
        assert_eq!(heading.role, SemanticRole::ColumnHeader);
        assert_eq!(heading.name.as_deref(), Some("Sunday"));
        let week = initial
            .unique_node_by_automation_id("month-0.weekday-0")
            .unwrap();
        assert_eq!(week.name.as_deref(), Some("Week Number"));
        assert_eq!(headings.borrow().len(), 7);
        let date_id = "month-0.cell-2025-10-20";
        let passive = initial.unique_node_by_automation_id(date_id).unwrap();
        assert_eq!(passive.role, SemanticRole::GridCell);
        assert!(!passive.focusable);
        assert!(
            initial
                .unique_node_by_automation_id("month-0.cell-2025-10-09")
                .is_none()
        );
        assert!(
            initial
                .nodes
                .iter()
                .all(|node| node.name.as_deref() != Some("Marker 20"))
        );
        let source = observed
            .borrow()
            .iter()
            .find(|day| day.get_val().date == date("2025-10-20"))
            .unwrap()
            .clone();
        let count = observed.borrow().len();
        calendar.context().next_month().unwrap();
        let after = idle(calendar.as_mut(), ctx, size).unwrap();
        assert_eq!(observed.borrow().len(), count);
        assert_eq!(source.get_val().display_month, date("2025-11-01"));
        assert_eq!(
            after
                .unique_node_by_automation_id("month-0.weekday-1")
                .unwrap()
                .id,
            heading.id
        );
    });
}

#[test]
fn calendar_grid_reports_each_months_instance_of_a_day_in_display_order() {
    with_build_context(|ctx| {
        let october = date("2025-10-01");
        let september = date("2025-09-01");
        let disabled = date("2025-10-02");
        let hidden = date("2025-10-03");
        let selected = State::new(CalendarSelection::Single(october));
        let state = CalendarState::new(september).controlled_selection(selected.clone());
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &state,
                CalendarProps {
                    mode: CalendarMode::Single { required: false },
                    today: Some(october),
                    number_of_months: 2,
                    reverse_months: true,
                    show_outside_days: false,
                    disabled: vec![CalendarMatcher::Date(disabled)],
                    hidden: vec![CalendarMatcher::Date(hidden)],
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let context = calendar.context();
        let grid = context.grid().unwrap();
        assert_eq!(
            grid.iter().map(|month| month.month).collect::<Vec<_>>(),
            [october, september]
        );
        let in_october = context
            .day_at(october, date("2025-10-15"))
            .unwrap()
            .unwrap();
        assert_eq!(in_october.display_month, october);
        assert!(in_october.modifiers.today && in_october.modifiers.selected);
        assert!(!in_october.modifiers.outside && !in_october.modifiers.hidden);
        let in_september = context.day_at(october, september).unwrap().unwrap();
        assert_eq!(in_september.display_month, september);
        assert!(in_september.modifiers.outside && in_september.modifiers.hidden);
        assert!(!context.select_day_at(october, september).unwrap());
        assert!(!context.focus_day_at(october, september).unwrap());
        assert!(
            context
                .day_at(disabled, october)
                .unwrap()
                .unwrap()
                .modifiers
                .disabled
        );
        assert!(!context.focus_day_at(disabled, october).unwrap());
        assert!(
            context
                .day_at(hidden, october)
                .unwrap()
                .unwrap()
                .modifiers
                .hidden
        );
        assert!(
            context
                .day_at(october, date("2025-08-01"))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            grid[1]
                .weeks
                .last()
                .unwrap()
                .days
                .iter()
                .find(|day| day.date == october),
            Some(&in_september)
        );

        selected.set(CalendarSelection::None);
        assert!(
            !context
                .day_at(october, october)
                .unwrap()
                .unwrap()
                .modifiers
                .selected
        );
    });
}

#[test]
fn calendar_numerals_match_the_numbering_systems_and_preserve_native_date_ids() {
    let systems = [
        (CalendarNumerals::Latin, "0123456789"),
        (CalendarNumerals::ArabicIndic, "٠١٢٣٤٥٦٧٨٩"),
        (CalendarNumerals::ExtendedArabicIndic, "۰۱۲۳۴۵۶۷۸۹"),
        (CalendarNumerals::Devanagari, "०१२३४५६७८९"),
        (CalendarNumerals::Bengali, "০১২৩৪৫৬৭৮৯"),
        (CalendarNumerals::Gurmukhi, "੦੧੨੩੪੫੬੭੮੯"),
        (CalendarNumerals::Gujarati, "૦૧૨૩૪૫૬૭૮૯"),
        (CalendarNumerals::Odia, "୦୧୨୩୪୫୬୭୮୯"),
        (CalendarNumerals::TamilDecimal, "௦௧௨௩௪௫௬௭௮௯"),
        (CalendarNumerals::Telugu, "౦౧౨౩౪౫౬౭౮౯"),
        (CalendarNumerals::Kannada, "೦೧೨೩೪೫೬೭೮೯"),
        (CalendarNumerals::Malayalam, "൦൧൨൩൪൫൬൭൮൯"),
    ];
    for (system, digits) in systems {
        assert_eq!(
            system.apply("Week 0123456789!".into()),
            format!("Week {digits}!")
        );
    }

    with_build_context(|ctx| {
        let mut calendar = Calendar::build(ctx).unwrap();
        calendar
            .configure(
                ctx,
                &Theme::default(),
                &CalendarState::new(date("2025-10-15")),
                CalendarProps {
                    mode: CalendarMode::Single { required: false },
                    today: Some(date("2025-10-15")),
                    show_week_number: true,
                    numerals: CalendarNumerals::ArabicIndic,
                    ..Default::default()
                },
                CalendarEvents::default(),
            )
            .unwrap();
        let snapshot = idle(calendar.as_mut(), ctx, (880., 640.)).unwrap();
        let name = |id| {
            snapshot
                .unique_node_by_automation_id(id)
                .unwrap()
                .name
                .as_deref()
        };
        assert_eq!(name("month-0.grid"), Some("October ٢٠٢٥"));
        assert_eq!(
            name("month-0.day-2025-10-15"),
            Some("Today, Wednesday, October ١٥th, ٢٠٢٥")
        );
        assert_eq!(name("month-0.week-0.number"), Some("Week 40"));
        assert_eq!(
            calendar.context().snapshot().unwrap().month,
            date("2025-10-01")
        );
    });
}
