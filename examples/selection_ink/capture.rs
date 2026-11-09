use gfx_ui_shadcn::gfx_ui::automation::UiAutomation;
use serde_json::json;
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = super::scene::appearance();
    ui.wait_for_id("plain").visible().await?;
    ui.invoke_command("selection.clear").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-selection-ink-{style}-{mode}-none.png"
    ))?;
    let mut cases = Vec::new();
    for id in ["background", "plain", "transparent", "colored", "partial"] {
        ui.invoke_command(format!("selection.{id}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
        let path = format!("native-selection-ink-{style}-{mode}-{id}.png");
        ui.screenshot_full()
            .await?
            .save(format!("artifacts/{path}"))?;
        let ranges = super::scene::RANGES
            .lock()
            .expect("selection readings")
            .iter()
            .rev()
            .find(|reading| reading.id == id)
            .expect("native selected range")
            .rects
            .clone();
        cases.push(json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},"screenshot":path,"selection_rects":ranges}));
    }
    std::fs::write(
        format!("artifacts/native-selection-ink-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&json!({"style":style,"mode":mode,"cases":cases}))?,
    )?;
    Ok(())
}
