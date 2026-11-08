use gfx_ui_shadcn::gfx_ui::automation::{Screenshot, UiAutomation};
use std::time::Duration;
fn sample(image: &Screenshot, bounds: &serde_json::Value) -> [u8; 3] {
    let scale = image.width() as f64 / 688.;
    let x = ((bounds["x"].as_f64().unwrap() + bounds["width"].as_f64().unwrap() / 2.) * scale)
        .floor() as usize;
    let y = ((bounds["y"].as_f64().unwrap() + 1.) * scale).floor() as usize;
    image.rgba8()[(y * image.width() as usize + x) * 4..][..3]
        .try_into()
        .unwrap()
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("theme-root").visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = format!("{style}-{mode}");
    let mut phases = Vec::new();
    let mut identities = Vec::new();
    for phase in ["zero", "width", "token"] {
        if phase == "width" {
            ui.invoke_command("progress-style.width").await?;
        } else if phase == "token" {
            ui.invoke_command("progress-style.recolor").await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("progress-style.measure").await?;
        let image = ui.screenshot_full().await?;
        image.save(format!(
            "artifacts/native-progress-style-{name}-{phase}.png"
        ))?;
        // Value is correctly aria-hidden in the source: measure it through the native tree,
        // without changing production accessibility just to make the test discover it.
        let mut rows: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read("artifacts/progress-style-boxes.json")?)?;
        let mut current = Vec::new();
        for row in &mut rows {
            let id = row["id"].as_str().unwrap().to_owned();
            let pixel = sample(&image, &row["box"]);
            let expected = if id.starts_with("custom-") {
                [190, 90, 40]
            } else if phase == "token" {
                [40, 150, 100]
            } else {
                [80, 110, 140]
            };
            if phase == "zero" {
                anyhow::ensure!(pixel != expected, "{id}: default invented a border");
            } else {
                anyhow::ensure!(
                    pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2),
                    "{phase}/{id}: border color {pixel:?}, expected {expected:?}"
                );
            }
            row["pixel"] = serde_json::json!(pixel);
            current.push(row["owner"].clone());
        }
        if phase == "zero" {
            identities = current;
        } else {
            anyhow::ensure!(
                identities == current,
                "theme or border width replaced owners"
            );
        }
        phases.push(serde_json::json!({"phase":phase,"rows":rows}));
    }
    std::fs::write(
        format!("artifacts/native-progress-style-{name}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"phases":phases,"stable_owners":true}),
        )?,
    )?;
    Ok(())
}
