use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    semantics::{AutomationBounds, AutomationSnapshot},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn bounds(b: AutomationBounds) -> serde_json::Value {
    serde_json::json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
fn read(snapshot: &AutomationSnapshot) -> anyhow::Result<serde_json::Value> {
    let input = snapshot
        .unique_node_by_automation_id("input")
        .ok_or_else(|| anyhow::anyhow!("Missing input"))?;
    let anchor = snapshot
        .unique_node_by_automation_id("anchor")
        .ok_or_else(|| anyhow::anyhow!("Missing anchor"))?;
    let popup = snapshot
        .nodes
        .iter()
        .find(|n| n.automation_id.as_deref() == Some("content"))
        .ok_or_else(|| anyhow::anyhow!("Missing popup"))?;
    Ok(
        serde_json::json!({"input":bounds(input.bounds),"anchor":bounds(anchor.bounds),"popup":bounds(popup.bounds),"expanded":input.expanded,
    "options":snapshot.nodes.iter().filter(|n|n.visible&&n.automation_id.as_deref().is_some_and(|id|id.starts_with("item-"))).map(|n|serde_json::json!({"name":n.automation_id,"box":bounds(n.bounds)})).collect::<Vec<_>>()}),
    )
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("input").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.find_by_id("input").await?.click().await?;
    let (style, mode) = super::choice();
    let suffix = super::suffix();
    let mut phases = Vec::new();
    for op in ["open", "resize", "move", "reset"] {
        if op != "open" {
            ui.invoke_command(format!("anchor.{op}")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let state = read(&ui.semantics_snapshot().await?)?;
        let frame = format!("artifacts/native-combobox-anchor-{style}-{mode}{suffix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(serde_json::json!({"op":op,"state":state,"frame":frame}));
    }
    std::fs::write(
        format!("artifacts/native-combobox-anchor-{style}-{mode}{suffix}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"kind":if super::bare(){"bare"}else{"input"},"phases":phases,"reduced_motion":true,"full_component_parity":false,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/combobox-anchor-browser.json")?))}),
        )?,
    )?;
    Ok(())
}
