//! Actual standalone native TooltipContent acceptance. Controller interaction has separate oracles.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/tooltip_content_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode},
};
use std::time::Duration;
fn env(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.into())
}
#[component(hierarchy:root,initialize:initialize)]
struct Scene {
    #[child]
    root: fixture::Scene,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.configure(
            ctx,
            if env("SHADCN_STYLE", "nova") == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
            if env("SHADCN_MODE", "light") == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            env("SHADCN_RTL", "0") == "1",
            if env("SHADCN_FLOW", "ltr") == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
        )
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Tooltip content".into(),
        width: 640,
        height: 840,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let prefix = format!(
            "artifacts/native-tooltips-{}-{}-{}-{}",
            env("SHADCN_STYLE", "nova"),
            env("SHADCN_MODE", "light"),
            if env("SHADCN_RTL", "0") == "1" {
                "rtl"
            } else {
                "ltr"
            },
            env("SHADCN_FLOW", "ltr")
        );
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-tooltip-content").step(
                "standalone source placement",
                move |ui| {
                    let prefix = prefix.clone();
                    async move {
                        ui.wait_for_id("inline-end-end-popup").visible().await?;
                        ui.move_mouse((630.0, 830.0)).await?;
                        ui.wait_until_idle(Duration::from_secs(3)).await?;
                        ui.render_frame().await?;
                        let snapshot = ui.semantics_snapshot().await?;
                        assert!(
                            !snapshot.nodes.iter().any(|n| n.focused),
                            "static content must not acquire focus"
                        );
                        std::fs::write(
                            format!("{prefix}.json"),
                            serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                        )?;
                        ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                        Ok(())
                    }
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
