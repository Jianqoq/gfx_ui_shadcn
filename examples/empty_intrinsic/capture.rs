use gfx_ui_shadcn::gfx_ui::{
    automation::{Screenshot, UiAutomation},
    semantics::AutomationBounds,
};
use std::time::Duration;
const NAMES: [&str; 8] = [
    "natural",
    "natural-svg",
    "tall",
    "tall-svg",
    "icon",
    "icon-svg",
    "authored",
    "authored-svg",
];

fn green(image: &Screenshot, bounds: AutomationBounds) -> usize {
    let scale = image.width() as f32 / 600.;
    let (x0, y0) = (
        (bounds.x * scale).floor() as usize,
        (bounds.y * scale).floor() as usize,
    );
    let (x1, y1) = (
        ((bounds.x + bounds.width) * scale).ceil() as usize,
        ((bounds.y + bounds.height) * scale).ceil() as usize,
    );
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let pixel = &image.rgba8()[(y * image.width() as usize + x) * 4..][..3];
            if pixel
                .iter()
                .zip([16u8, 136, 88])
                .all(|(a, b)| a.abs_diff(b) <= 3)
            {
                count += 1;
            }
        }
    }
    count
}
async fn capture(
    ui: &UiAutomation,
    name: &str,
    phase: &str,
    style: &str,
) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!(
        "artifacts/native-empty-intrinsic-{name}-{phase}.png"
    ))?;
    let mut rows = Vec::new();
    for id in NAMES {
        let node = ui.find_by_id(id).await?.snapshot().await?;
        let b = node.bounds;
        let expected = match id {
            "natural" if phase == "icon" => {
                let s = if style == "nova" { 32. } else { 40. };
                (s, s)
            }
            "natural-svg" if phase == "icon" => {
                let s = if style == "nova" { 16. } else { 24. };
                (s, s)
            }
            "natural" | "natural-svg" if phase == "swap" => (10.5, 21.),
            "natural" | "natural-svg" => (24., 12.),
            "tall" | "tall-svg" => (10.5, 21.),
            "icon" => {
                let s = if style == "nova" { 32. } else { 40. };
                (s, s)
            }
            "icon-svg" => {
                let s = if style == "nova" { 16. } else { 24. };
                (s, s)
            }
            _ => (48., 18.),
        };
        anyhow::ensure!(
            (b.width - expected.0).abs() < 0.02 && (b.height - expected.1).abs() < 0.02,
            "{style}/{phase}/{id}: expected {expected:?}, got {b:?}"
        );
        let ink = if id.ends_with("-svg") {
            green(&image, b)
        } else {
            0
        };
        if id.ends_with("-svg") {
            anyhow::ensure!(
                ink as f32 > b.width * b.height * 0.3,
                "{phase}/{id}: SVG has no expected raster ink ({ink})"
            );
        }
        rows.push(
            serde_json::json!({"id":id,"owner":format!("{:?}",node.id),"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},"green_pixels":ink}),
        );
    }
    Ok(serde_json::json!({"phase":phase,"rows":rows}))
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("natural-svg").visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = format!("{style}-{mode}");
    let mut phases = Vec::new();
    phases.push(capture(&ui, &name, "idle", &style).await?);
    ui.invoke_command("empty-intrinsic.variant").await?;
    phases.push(capture(&ui, &name, "icon", &style).await?);
    ui.invoke_command("empty-intrinsic.variant").await?;
    phases.push(capture(&ui, &name, "restored", &style).await?);
    ui.invoke_command("empty-intrinsic.swap").await?;
    phases.push(capture(&ui, &name, "swap", &style).await?);
    for phase in phases.iter().skip(1) {
        for (before, after) in phases[0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .zip(phase["rows"].as_array().unwrap())
        {
            anyhow::ensure!(
                before["owner"] == after["owner"],
                "transition replaced a native owner"
            );
        }
    }
    std::fs::write(
        format!("artifacts/native-empty-intrinsic-{name}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"phases":phases,"owners_retained":true}),
        )?,
    )?;
    Ok(())
}
