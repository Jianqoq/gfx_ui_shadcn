use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn idle(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(())
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    idle(ui).await?;
    ui.invoke_command("marker.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("marker-case")
        .ok_or_else(|| anyhow::anyhow!("Missing native Marker readout"))?;
    let Some(AutomationValue::Text(text)) = &node.value else {
        anyhow::bail!("Missing native Marker state")
    };
    Ok(serde_json::from_str(text)?)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    ui.wait_for_id("button").visible().await?;
    let mut phases = Vec::new();
    for variant in ["separator", "border", "default", "separator"] {
        ui.invoke_command(format!("marker.{variant}")).await?;
        phases.push(json!({"variant":variant,"snapshot":read(&ui).await?}));
    }
    let snapshot = ui.semantics_snapshot().await?;
    let exposed_images = snapshot
        .nodes
        .iter()
        .filter(|n| {
            n.role == SemanticRole::Image && n.name.as_deref() == Some("Decorative marker icon")
        })
        .count();
    let button = snapshot
        .unique_node_by_automation_id("button")
        .ok_or_else(|| anyhow::anyhow!("Missing custom Marker button"))?;
    anyhow::ensure!(
        button.role == SemanticRole::Button && button.focusable && button.invokable,
        "Custom Marker root lost caller semantics"
    );
    ui.find_by_name("the details").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("button").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let b = button.bounds;
    ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
        .await?;
    ui.click((880., 1080.), MouseButton::Left).await?;
    ui.wait_for_id("button").focused(false).await?;
    let activation = read(&ui).await?["state"].clone();
    anyhow::ensure!(
        activation["presses"] == 2 && exposed_images == 0,
        "Marker activation or decoration semantics differ"
    );
    let frame = format!("artifacts/native-marker-{style}-{mode}-default.png");
    ui.screenshot_full().await?.save(&frame)?;
    let reference = std::fs::read("tests/fixtures/marker-browser.json")?;
    std::fs::write(
        format!("artifacts/native-marker-{style}-{mode}-default.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"name":"default","phases":phases,
            "activation":activation,"exposedImages":exposed_images,"frame":frame,
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(reference)),
            "full_component_parity":false
        }))?,
    )?;
    Ok(())
}
