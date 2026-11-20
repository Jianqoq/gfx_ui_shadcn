//! Actual operating-system window acceptance for pinned native Bubble parts.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/bubble_fixture.rs"]
mod fixture;
#[path = "bubbles/reaction_padding.rs"]
mod reaction_padding;
use gfx_ui_shadcn::{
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
        let style = if env("SHADCN_STYLE", "nova") == "vega" {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if env("SHADCN_MODE", "light") == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        };
        if reaction_padding::requested() {
            reaction_padding::configure(&mut self.root, ctx, style, mode)
        } else {
            self.root.configure(ctx, style, mode)
        }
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
        title: "Native Base Bubbles".into(),
        width: 640,
        height: 840,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if reaction_padding::requested() {
        let path = format!(
            "artifacts/native-bubble-reaction-padding-{}-{}.png",
            env("SHADCN_STYLE", "nova"),
            env("SHADCN_MODE", "light")
        );
        window = window.spawn_automation_test(1, reaction_padding::scenario(path));
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let prefix = format!(
            "artifacts/native-bubbles-{}-{}",
            env("SHADCN_STYLE", "nova"),
            env("SHADCN_MODE", "light")
        );
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-bubbles").step("four native Bubble parts", move |ui| {
                let prefix = prefix.clone();
                async move {
                    ui.wait_for_id("destructive-end-content").visible().await?;
                    ui.move_mouse((630.0, 830.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    ui.render_frame().await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    assert!(
                        snapshot.nodes.iter().all(|n| !n.focusable && !n.invokable),
                        "default Bubble parts are passive containers"
                    );
                    std::fs::write(
                        format!("{prefix}.json"),
                        serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                    )?;
                    ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                    Ok(())
                }
            }),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
