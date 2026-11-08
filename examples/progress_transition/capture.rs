use gfx_ui_shadcn::gfx_ui::{
    automation::{Screenshot, UiAutomation},
    semantics::AutomationBounds,
};
use std::time::Duration;
fn bounds(value: AutomationBounds) -> serde_json::Value {
    serde_json::json!({"x":value.x,"y":value.y,"width":value.width,"height":value.height})
}
async fn rows(ui: &UiAutomation) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut rows = Vec::new();
    for id in ["default", "authored", "modern"] {
        let root = ui.find_by_id(id).await?.snapshot().await?;
        let track = ui
            .find_by_id(format!("{id}-track"))
            .await?
            .snapshot()
            .await?;
        let indicator = ui
            .find_by_id(format!("{id}-indicator"))
            .await?
            .snapshot()
            .await?;
        rows.push(serde_json::json!({"id":id,"owner":format!("{:?}",root.id),"box":bounds(root.bounds),
            "track":bounds(track.bounds),"indicator":bounds(indicator.bounds),"value_text":root.value_text}));
    }
    Ok(rows)
}
async fn shot(ui: &UiAutomation, name: &str, time: f64) -> anyhow::Result<Screenshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!(
        "artifacts/native-progress-transition-{name}-{time}.png"
    ))?;
    Ok(image)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("default").visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = format!("{style}-{mode}");
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let initial = rows(&ui).await?;
    ui.invoke_command("progress-transition.advance").await?;
    // A presented frame installs the transition slots before they are paused/seeked. Completed
    // slots remain addressable too; no sleep or second animation clock is used.
    ui.screenshot_full().await?;
    let mut frames = Vec::new();
    for (index, time) in [0., 37.5, 75., 112.5, 150.].into_iter().enumerate() {
        ui.invoke_command(format!("progress-transition.seek{index}"))
            .await?;
        shot(&ui, &name, time).await?;
        frames.push(serde_json::json!({"time":time,"rows":rows(&ui).await?}));
    }
    std::fs::write(
        format!("artifacts/native-progress-transition-{name}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"initial":initial,"frames":frames}),
        )?,
    )?;
    Ok(())
}
