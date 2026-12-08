//! Authored native Calendar root, its own children, and its own pointer handler.
use gfx_ui_shadcn::{
    calendar::{CalendarEvents, CalendarMode, CalendarProps, CalendarRender, CalendarState},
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
        semantics::{AutomationValue, SemanticRole},
        var::StateCell,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::time::Duration;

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
                ..Default::default()
            },
            CalendarEvents::default(),
        )?;
        Ok(())
    }
}

async fn compare(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("exchange-heading").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let calendar = ui.find_by_id("exchange-calendar").await?;
    let before = calendar.snapshot().await?;
    anyhow::ensure!(before.role == SemanticRole::Group);
    anyhow::ensure!(before.name.as_deref() == Some("Exchange sessions"));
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
    ui.wait_until_idle(Duration::from_secs(4)).await?;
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
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("calendar-render").step("Use an authored Calendar root", compare),
    );
    AppRunner::new(Demo { window }).run(())
}
