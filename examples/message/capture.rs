use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("message.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("message-scene")
        .ok_or_else(|| anyhow::anyhow!("Missing Message scene"))?;
    let Some(AutomationValue::Text(value)) = &node.value else {
        anyhow::bail!("Missing Message state");
    };
    Ok(serde_json::from_str(value)?)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    ui.wait_for_id("message-scene").visible().await?;
    ui.move_mouse((890., 550.)).await?;
    let mut phases = Vec::new();
    for input in super::fixture::cases() {
        let name = input["name"].as_str().unwrap();
        ui.invoke_command(format!("message.{name}")).await?;
        let snapshot = read(&ui).await?;
        let frame = format!("artifacts/native-message-{style}-{mode}-{name}.png");
        ui.screenshot_full().await?.save(&frame)?;
        let hash = format!("{:x}", Sha256::digest(std::fs::read(&frame)?));
        phases.push(json!({"name": name, "snapshot": snapshot, "frame": frame, "sha256": hash}));
    }
    std::fs::write(
        format!("artifacts/native-message-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({
            "style": style, "mode": mode, "phases": phases, "capture_completed": true,
            "reference_sha256": format!("{:x}", Sha256::digest(std::fs::read("tests/fixtures/message-browser.json")?)),
            "full_component_parity": false
        }))?,
    )?;
    Ok(())
}
