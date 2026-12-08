//! The exported date button follows authored focus outside a Calendar grid.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    calendar::{
        CalendarDate, CalendarDay, CalendarDayButton, CalendarDayButtonProps, CalendarDayModifiers,
        EnglishCalendarLocale,
    },
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::StateCell,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::{rc::Rc, time::Duration};

#[component(hierarchy:root {toggle date})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    toggle: Button,
    #[child]
    date: CalendarDayButton,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(24.))
            .gap(px(8.));
        let date: CalendarDate = "2025-10-15".parse()?;
        let day = StateCell::new(CalendarDay {
            date,
            display_month: date.first_of_month(),
            modifiers: CalendarDayModifiers {
                range_end: true,
                ..Default::default()
            },
        });
        let theme = Theme::default();
        let request = day.clone();
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle date focus",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let mut day = request.get_val();
                day.modifiers.focused = !day.modifiers.focused;
                request.set_if_changed(day);
                Ok(())
            }),
        )?;
        self.toggle.root.automation_id("toggle-date-focus");
        let presses = StateCell::new(0_u32);
        let pressed = presses.clone();
        self.date.configure(
            ctx,
            &theme,
            CalendarDayButtonProps {
                day: &day,
                locale: Rc::new(EnglishCalendarLocale),
            },
            ButtonEvents::new(move |_| {
                pressed.set(pressed.get_val() + 1);
                Ok(())
            }),
        )?;
        self.date
            .root
            .root
            .automation_id("standalone-date")
            .semantic_value(&presses);
        Ok(())
    }
}

async fn compare(ui: UiAutomation) -> anyhow::Result<()> {
    let toggle = ui.find_by_id("toggle-date-focus").await?;
    let date = ui.find_by_id("standalone-date").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let initial = date.snapshot().await?;
    let bounds = initial.bounds;
    let fill = ui
        .screenshot_logical((
            bounds.x as u32 + 5,
            (bounds.y + bounds.height / 2.) as u32,
            1,
            1,
        ))
        .await?;
    anyhow::ensure!(
        fill.rgba8() == [23, 23, 23, 255],
        "unselected range endpoint did not use the primary fill: {:?}",
        fill.rgba8()
    );
    anyhow::ensure!(initial.name.as_deref() == Some("Wednesday, October 15th, 2025"));
    toggle.click().await?;
    ui.wait_for_id("standalone-date")
        .focused(true)
        .timeout(Duration::from_secs(2))
        .await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    anyhow::ensure!(date.snapshot().await?.value == Some(AutomationValue::Number(1.)));
    toggle.click().await?;
    ui.wait_for_id("toggle-date-focus").focused(true).await?;
    toggle.click().await?;
    ui.wait_for_id("standalone-date").focused(true).await?;
    anyhow::ensure!(date.snapshot().await?.id == initial.id);
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Calendar day button".into(),
        width: 330,
        height: 180,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("calendar-day-button")
            .step("Apply authored focus to a standalone day", compare),
    );
    AppRunner::new(Demo { window }).run(())
}
