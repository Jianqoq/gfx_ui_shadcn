//! Authored native Calendar, month and grid roots retain their contents and interaction.
use gfx_ui_shadcn::{
    calendar::{
        CalendarDate, CalendarEvents, CalendarLayoutPart, CalendarLayoutStyle, CalendarLocale,
        CalendarMode, CalendarMonthTemplate, CalendarProps, CalendarRender, CalendarState,
        CalendarWeekTemplate,
    },
    gfx_ui::{
        Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::{pct, px},
        semantics::{AutomationValue, SemanticRole, SemanticText},
        var::StateCell,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::{rc::Rc, time::Duration};

struct VenueLocale;

impl CalendarLocale for VenueLocale {
    fn grid_label(&self, date: CalendarDate) -> String {
        format!("Trading dates for {}", self.caption(date))
    }

    fn previous_month_label(&self, target: Option<CalendarDate>) -> String {
        target.map_or_else(String::new, |date| {
            format!("Previous month {}", self.caption(date))
        })
    }

    fn next_month_label(&self, target: Option<CalendarDate>) -> String {
        target.map_or_else(
            || "No later month".into(),
            |date| format!("Next month {}", self.caption(date)),
        )
    }
}

#[component(hierarchy:root {calendar})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    calendar: CalendarRender<DynChildren>,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(16.))
            .color(Color::WHITE);
        let day = "2025-10-15".parse()?;
        let presses = StateCell::new(0_u32);
        self.calendar
            .root
            .automation_id("exchange-calendar")
            .semantic_role(SemanticRole::Group)
            .accessible_name("Exchange sessions")
            .semantic_value(&presses);
        self.calendar
            .root
            .on_mouse_down(ctx, MouseButton::Left, move |_| {
                presses.set(presses.get_val() + 1);
                Ok(())
            });
        let content = self.calendar.root.handle();
        let mut batch = content.batch();
        batch.push_with::<Text, _>(|text, _| {
            text.text("Exchange sessions".to_owned())
                .font_size(13.)
                .color(Color::rgba(13, 82, 201, 1.))
                .automation_id("exchange-heading");
            Ok(())
        })?;
        content.submit(batch)?;
        self.calendar.configure(
            ctx,
            &Theme::default(),
            &CalendarState::new(day),
            CalendarProps {
                mode: CalendarMode::Single { required: false },
                today: Some(day),
                start_month: Some("2025-09-01".parse()?),
                end_month: Some("2025-11-30".parse()?),
                locale: Rc::new(VenueLocale),
                month_template: Some(venue_month()),
                week_template: Some(venue_week()),
                layout_style: Some(CalendarLayoutStyle::new(|part, surface, _| {
                    if part == CalendarLayoutPart::MonthCaption {
                        surface.color(Color::rgba(222, 234, 249, 1.));
                    }
                    Ok(())
                })),
                ..Default::default()
            },
            CalendarEvents::default(),
        )?;
        Ok(())
    }
}

fn venue_month() -> CalendarMonthTemplate {
    CalendarMonthTemplate::new::<DynChildren, DynChildren, _>(|month, grid, _, context| {
        month.surface_mut().color(Color::rgba(231, 240, 251, 1.));
        grid.surface_mut().color(Color::rgba(213, 238, 219, 1.));
        let heading = context.month.map_state(|date| {
            date.map(|date| format!("Period {date}"))
                .unwrap_or_default()
        });
        let id = format!("period-{}", context.index);
        month
            .handle()
            .push_with::<Text, _>(move |text, _| {
                text.text(heading.clone())
                    .font_size(13.)
                    .color(Color::rgba(36, 57, 83, 1.))
                    .automation_id(id)
                    .semantic_role(SemanticRole::Heading)
                    .accessible_name(&heading);
                Ok(())
            })
            .map_err(anyhow::Error::new)?;
        Ok(())
    })
}

fn venue_week() -> CalendarWeekTemplate {
    CalendarWeekTemplate::new::<DynChildren, _>(|row, _, context| {
        if context.row_index == 0 {
            row.surface_mut().color(Color::rgba(245, 236, 205, 1.));
            row.accessible_name(SemanticText::computed(move || {
                context
                    .week
                    .get_val()
                    .map(|week| format!("Week beginning {}", week.first))
                    .unwrap_or_default()
            }));
        }
        Ok(())
    })
}

async fn compare(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("exchange-heading").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let calendar = ui.find_by_id("exchange-calendar").await?;
    let before = calendar.snapshot().await?;
    anyhow::ensure!(before.role == SemanticRole::Group);
    anyhow::ensure!(before.name.as_deref() == Some("Exchange sessions"));
    let month = ui.find_by_id("month-0").await?;
    let grid = ui.find_by_id("month-0.grid").await?;
    let caption = ui.find_by_id("month-0.caption").await?;
    let week = ui.find_by_id("month-0.week-0").await?;
    let previous = ui.find_by_id("previous").await?;
    let next = ui.find_by_id("next").await?;
    let first_previous = previous.snapshot().await?;
    let first_next = next.snapshot().await?;
    anyhow::ensure!(first_previous.name.as_deref() == Some("Previous month September 2025"));
    anyhow::ensure!(first_next.name.as_deref() == Some("Next month November 2025"));
    let month_id = month.snapshot().await?.id;
    let first_caption = caption.snapshot().await?;
    anyhow::ensure!(first_caption.role == SemanticRole::Group);
    let first_grid = grid.snapshot().await?;
    anyhow::ensure!(first_grid.role == SemanticRole::Grid);
    anyhow::ensure!(first_grid.name.as_deref() == Some("Trading dates for October 2025"));
    let first_week = week.snapshot().await?;
    anyhow::ensure!(first_week.role == SemanticRole::Row);
    anyhow::ensure!(first_week.name.as_deref() == Some("Week beginning 2025-09-28"));
    ui.wait_for_name("Period 2025-10-01").visible().await?;
    ui.click(
        (before.bounds.x + 3., before.bounds.y + 3.),
        MouseButton::Left,
    )
    .await?;
    anyhow::ensure!(calendar.snapshot().await?.value == Some(AutomationValue::Number(1.)));
    let october = ui.find_by_id("month-0.day-2025-10-15").await?;
    october.focus().await?;
    ui.wait_for_id("month-0.day-2025-10-15")
        .focused(true)
        .await?;
    ui.press_key(Key::Named(NamedKey::PageDown)).await?;
    ui.wait_for_id("month-0.day-2025-11-15")
        .focused(true)
        .await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    anyhow::ensure!(
        ui.find_by_id("month-0.cell-2025-11-15")
            .await?
            .snapshot()
            .await?
            .selected
            == Some(true)
    );
    let after = calendar.snapshot().await?;
    anyhow::ensure!(after.id == before.id && after.name == before.name);
    let current_previous = previous.snapshot().await?;
    let current_next = next.snapshot().await?;
    anyhow::ensure!(current_previous.id == first_previous.id && current_next.id == first_next.id);
    anyhow::ensure!(current_previous.name.as_deref() == Some("Previous month October 2025"));
    anyhow::ensure!(
        current_next.name.as_deref() == Some("No later month") && current_next.disabled
    );
    anyhow::ensure!(month.snapshot().await?.id == month_id);
    let current_grid = grid.snapshot().await?;
    anyhow::ensure!(current_grid.id == first_grid.id);
    let current_caption = caption.snapshot().await?;
    anyhow::ensure!(current_caption.id == first_caption.id);
    let bounds = current_caption.bounds;
    let caption_fill = ui
        .screenshot_logical((bounds.x as u32 + 38, bounds.y as u32 + 2, 1, 1))
        .await?;
    anyhow::ensure!(caption_fill.rgba8() == [222, 234, 249, 255]);
    anyhow::ensure!(current_grid.name.as_deref() == Some("Trading dates for November 2025"));
    let current_week = week.snapshot().await?;
    anyhow::ensure!(current_week.id == first_week.id);
    anyhow::ensure!(current_week.name.as_deref() == Some("Week beginning 2025-10-26"));
    ui.wait_for_name("Period 2025-11-01").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let last_day = ui
        .find_by_id("month-0.cell-2025-11-30")
        .await?
        .snapshot()
        .await?
        .bounds;
    anyhow::ensure!((last_day.width, last_day.height) == (196., 196.));
    let bounds = current_grid.bounds;
    let grid_fill = ui
        .screenshot_logical((bounds.x as u32 + 1, bounds.y as u32 + 1, 1, 1))
        .await?;
    anyhow::ensure!(grid_fill.rgba8() == [213, 238, 219, 255]);
    let bounds = current_week.bounds;
    let week_fill = ui
        .screenshot_logical((bounds.x as u32 + 1, bounds.y as u32 + 1, 1, 1))
        .await?;
    anyhow::ensure!(week_fill.rgba8() == [245, 236, 205, 255]);
    let heading = ui
        .find_by_id("exchange-heading")
        .await?
        .snapshot()
        .await?
        .bounds;
    anyhow::ensure!(heading.width > 0. && heading.height > 0.);
    let image = ui
        .screenshot_logical((
            heading.x.max(0.) as u32,
            heading.y.max(0.) as u32,
            heading.width.ceil() as u32,
            heading.height.ceil() as u32,
        ))
        .await?;
    anyhow::ensure!(
        image
            .rgba8()
            .as_chunks::<4>()
            .0
            .iter()
            .any(|rgba| rgba[0] < 70 && (55..130).contains(&rgba[1]) && rgba[2] > 150),
        "the authored heading did not paint in its native bounds {heading:?}"
    );
    std::fs::create_dir_all("artifacts")?;
    ui.screenshot_full()
        .await?
        .save("artifacts/native-calendar-render.png")?;
    previous.click().await?;
    previous.click().await?;
    ui.wait_for_name("Go to the Previous Month")
        .visible()
        .await?;
    anyhow::ensure!(previous.snapshot().await?.disabled);
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Authored Calendar".into(),
        width: 460,
        // The pinned Calendar gives its one-day final week the full row width.
        height: 580,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("calendar-render")
            .step("Use authored Calendar containers", compare),
    );
    AppRunner::new(Demo { window }).run(())
}
