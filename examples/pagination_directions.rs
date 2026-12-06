#[path = "pagination_direction/fixture.rs"]
mod fixture;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
        motion::MotionPolicy,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

struct Profile {
    style: Style,
    mode: Mode,
    logical: bool,
    width: u32,
}

impl Profile {
    fn current() -> Self {
        Self {
            style: if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
            mode: if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            logical: std::env::var("SHADCN_PAGINATION_RECIPE").as_deref() == Ok("logical"),
            width: if std::env::var("SHADCN_WIDTH").as_deref() == Ok("580") {
                580
            } else {
                720
            },
        }
    }
}

impl WidgetInit for fixture::Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let profile = Profile::current();
        let theme = Theme::new(profile.mode, profile.style);
        theme.motion.set(MotionPolicy::Instant);
        self.configure(ctx, &theme, profile.logical)?;
        self.register_commands(ctx)
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}

fn main() -> anyhow::Result<()> {
    let profile = Profile::current();
    let title = "shadcn/ui Native Pagination Directions";
    let mut window = Window::new(WindowConfig {
        title: title.into(),
        width: profile.width,
        height: 140,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-pagination-directions").step(
                "Direction keeps the current page and reverses visual order",
                move |ui| async move {
                    let timeout = Duration::from_secs(5);
                    ui.wait_until_idle(timeout).await?;
                    ui.find_by_id("current").await?.focus().await?;
                    let initial = ui.find_by_id("current").await?.snapshot().await?.id;
                    ui.invoke_command("pagination.inherited").await?;
                    ui.wait_until_idle(timeout).await?;
                    let previous = ui.find_by_id("previous").await?.snapshot().await?;
                    let next = ui.find_by_id("next").await?.snapshot().await?;
                    assert!(previous.bounds.x > next.bounds.x);
                    if profile.width < 640 {
                        assert!(previous.bounds.width < 40.0);
                        assert!(next.bounds.width < 40.0);
                    } else {
                        assert!(previous.bounds.width > 90.0);
                    }
                    let current = ui.find_by_id("current").await?.snapshot().await?;
                    assert!(current.focused);
                    assert_eq!(current.id, initial);
                    assert_eq!(current.current_page, Some(true));
                    let style = if profile.style == Style::Vega {
                        "vega"
                    } else {
                        "nova"
                    };
                    let mode = if profile.mode == Mode::Dark {
                        "dark"
                    } else {
                        "light"
                    };
                    let recipe = if profile.logical {
                        "logical"
                    } else {
                        "physical"
                    };
                    ui.screenshot_full().await?.save(format!(
                        "artifacts/native-pagination-directions-{style}-{mode}-{recipe}-{}.png",
                        profile.width
                    ))?;
                    ui.invoke_command("pagination.reset").await?;
                    ui.wait_until_idle(timeout).await?;
                    let previous = ui.find_by_id("previous").await?.snapshot().await?;
                    let next = ui.find_by_id("next").await?.snapshot().await?;
                    assert!(previous.bounds.x < next.bounds.x);
                    let current = ui.find_by_id("current").await?.snapshot().await?;
                    assert!(current.focused);
                    assert_eq!(current.id, initial);
                    if !profile.logical && profile.width == 720 {
                        let more = ui.find_by_id("pagination-more").await?;
                        let baseline = more.snapshot().await?;
                        let mut states = Vec::new();
                        for phase in [
                            "fallback",
                            "ancestor",
                            "local",
                            "ancestor-changed",
                            "revealed",
                            "restored",
                        ] {
                            ui.invoke_command(format!("pagination.color.{phase}"))
                                .await?;
                            ui.wait_until_idle(timeout).await?;
                            let item = more.snapshot().await?;
                            assert_eq!(item.id, baseline.id);
                            assert_eq!(item.bounds, baseline.bounds);
                            let center = item.bounds.center().unwrap();
                            states.push(serde_json::json!({
                                "phase": phase,
                                "box": [center.0 - 8.0, center.1 - 8.0, 16.0, 16.0],
                            }));
                            ui.screenshot_full().await?.save(format!(
                                "artifacts/native-pagination-ellipsis-{style}-{mode}-{phase}.png"
                            ))?;
                        }
                        std::fs::write(
                            format!("artifacts/native-pagination-ellipsis-{style}-{mode}.json"),
                            serde_json::to_string_pretty(&states)?,
                        )?;
                    }
                    println!(
                        "{style} {mode} {recipe} {} directions passed",
                        profile.width
                    );
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
