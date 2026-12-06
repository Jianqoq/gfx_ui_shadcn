//! Native window raster witness for the official mixed-script Label scene.
#[path = "support/label_bidi_scene.rs"]
mod fixture;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        macros::app,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

fn profile() -> (String, String, Value) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let source: Value = serde_json::from_str(fixture::BROWSER_FIXTURE).unwrap();
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|report| report["style"] == style && report["mode"] == mode)
        .unwrap()
        .clone();
    (style, mode, report)
}
impl WidgetInit for fixture::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.configure(ctx, &profile().2)
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, source) = profile();
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let cases = source["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let id = case["id"].as_str().unwrap();
            let bounds = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
            json!({"id":id,"box":[bounds.x,bounds.y,bounds.width,bounds.height]})
        })
        .collect::<Vec<_>>();
    let prefix = format!("artifacts/native-label-bidi-{style}-{mode}");
    ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"cases":cases,
            "reference_sha256":format!("{:x}",Sha256::digest(fixture::BROWSER_FIXTURE))
        }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Label mixed scripts".into(),
        width: 504,
        height: 176,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-label-bidi").step("Mixed-script Label raster", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
