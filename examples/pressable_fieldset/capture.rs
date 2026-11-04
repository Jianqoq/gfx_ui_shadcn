use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/pressable-fieldset-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode && r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing official button scope case"))?;
    ui.wait_for_id("body-dialog").visible().await?;
    ui.move_mouse((580., 680.)).await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("pressable.{op}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("pressable.read").await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot
            .unique_node_by_automation_id("pressable-case")
            .ok_or_else(|| anyhow::anyhow!("Missing native button scope readout"))?;
        let Some(AutomationValue::Text(text)) = &status.value else {
            anyhow::bail!("Missing native button scope value");
        };
        let mut state: Value = serde_json::from_str(text)?;
        for control in state["controls"].as_array_mut().unwrap() {
            let id = control["name"].as_str().unwrap().to_owned();
            let node = snapshot
                .unique_node_by_automation_id(&id)
                .ok_or_else(|| anyhow::anyhow!("Missing native button {id}"))?;
            control["nativeDisabled"] = json!(node.disabled);
            control["nativeFocusable"] = json!(node.focusable);
        }
        phases.push(json!({"op":op,"state":state}));
    }
    // Actual pointer focus survives authored ARIA disability, then Tab reaches the next
    // disabled-but-focusable disclosure. This cannot be proved with model projections.
    ui.find_by_id("legend-accordion").await?.click().await?;
    ui.invoke_command("pressable.own-disabled").await?;
    ui.wait_for_id("legend-accordion").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("legend-collapsible").focused(true).await?;
    let keyboard = json!(["legend-accordion", "legend-collapsible"]);
    anyhow::ensure!(
        keyboard == report["keyboard"],
        "Official/native ARIA-disabled Tab sequence differs"
    );
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let frame = format!("artifacts/native-pressable-fieldset-{style}-{mode}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    std::fs::write(
        format!("artifacts/native-pressable-fieldset-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"name":name,"phases":phases,"keyboard":keyboard,"frame":frame,"capture_completed":true,
            "reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/pressable-fieldset-browser.json")?)),"full_component_parity":false
        }))?,
    )?;
    Ok(())
}
