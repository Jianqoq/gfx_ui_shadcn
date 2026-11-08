//! Actual native Empty acceptance; same authored trees as the official reference.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/empty_fixture.rs"]
mod fixture;
#[path = "empties/svg_capture.rs"]
mod svg_capture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::time::Duration;
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        fixture::populate(&mut self.root, style())?;
        Ok(())
    }
}
fn style() -> Style {
    if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Empty parts".into(),
        width: 1040,
        height: 1000,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let recipe = style();
        let style = if recipe == Style::Nova {
            "nova"
        } else {
            "vega"
        };
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-empty").step(
                "six independent Empty parts",
                move |ui| async move {
                    ui.wait_for_id("light-standalone-heading").visible().await?;
                    ui.move_mouse((1020.0, 980.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    std::fs::write(
                        format!("artifacts/native-empty-{style}.json"),
                        serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                    )?;
                    let image = ui.screenshot_full().await?;
                    let ink = svg_capture::verify(&image, &snapshot, recipe)?;
                    std::fs::write(
                        format!("artifacts/native-empty-svg-ink-{style}.json"),
                        serde_json::to_string_pretty(&ink)?,
                    )?;
                    image.save(format!("artifacts/native-empty-{style}.png"))?;
                    assert_eq!(
                        snapshot
                            .unique_node_by_automation_id("light-icon-title")
                            .unwrap()
                            .heading_level,
                        None
                    );
                    ui.find_by_id("light-icon-create").await?.click().await?;
                    assert!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-icon-create")
                            .unwrap()
                            .focused
                    );
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
