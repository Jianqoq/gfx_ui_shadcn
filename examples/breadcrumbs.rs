//! Real native acceptance for the independently authored Breadcrumb parts.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        input::{Key, NamedKey},
        macros::app,
        semantics::AutomationValue,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[path = "support/capture.rs"]
mod capture;
#[path = "support/breadcrumb_fixture.rs"]
mod fixture;
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}
fn main() -> anyhow::Result<()> {
    let width = std::env::var("SHADCN_WIDTH")
        .unwrap_or_else(|_| "640".to_owned())
        .parse::<u32>()?;
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Breadcrumb".into(),
        width,
        height: 360,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".to_owned());
        let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned());
        let variant = if std::env::var_os("SHADCN_CUSTOM_COLOR").is_some() {
            "-custom"
        } else {
            ""
        };
        let prefix = format!("artifacts/native-breadcrumbs-{style}-{mode}-{width}{variant}");
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-breadcrumb").step(
                "same source parts and native Enter/Space/Tab navigation",
                move |ui| {
                    let prefix = prefix.clone();
                    async move {
                        std::fs::create_dir_all("artifacts")?;
                        ui.wait_for_id("home").visible().await?;
                        ui.move_mouse((width as f32 - 5.0, 355.0)).await?;
                        ui.wait_until_idle(std::time::Duration::from_secs(2))
                            .await?;
                        let snapshot = ui.semantics_snapshot().await?;
                        std::fs::write(
                            format!("{prefix}.json"),
                            serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                        )?;
                        ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                        let home = ui.find_by_id("home").await?.snapshot().await?;
                        let (x, y) = home.bounds.center().unwrap();
                        ui.move_mouse((x, y)).await?;
                        ui.wait_until_idle(std::time::Duration::from_secs(2))
                            .await?;
                        ui.screenshot_full()
                            .await?
                            .save(format!("{prefix}-hover.png"))?;
                        ui.find_by_id("home").await?.focus().await?;
                        ui.press_key(Key::Named(NamedKey::Enter)).await?;
                        ui.wait_for_id("status").value("#home;").await?;
                        ui.press_key(Key::Named(NamedKey::Space)).await?;
                        let status = ui.find_by_id("status").await?.snapshot().await?;
                        assert_eq!(
                            status.value,
                            Some(AutomationValue::Text("#home;".to_owned()))
                        );
                        ui.press_key(Key::Named(NamedKey::Tab)).await?;
                        ui.wait_for_id("docs").focused(true).await?;
                        ui.find_by_id("docs").await?.click().await?;
                        ui.wait_for_id("status").value("#home;#components;").await?;
                        Ok(())
                    }
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
