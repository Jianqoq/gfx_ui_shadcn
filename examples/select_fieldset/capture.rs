//! Explicit current-model reads avoid cached prepare-only diagnostics for property changes.
use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-fieldset-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode && r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing official Select/FieldSet scene"))?;
    ui.wait_for_id("trigger").visible().await?;
    if !report["phases"][0]["state"]["probe"].is_null() {
        ui.wait_for_id("portal-probe").visible().await?;
    }
    ui.move_mouse((590., 530.)).await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("select-fieldset.{op}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("select-fieldset.read").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot
            .unique_node_by_automation_id("select-fieldset-case")
            .ok_or_else(|| anyhow::anyhow!("Missing native scope readout"))?;
        let Some(AutomationValue::Text(text)) = &status.value else {
            anyhow::bail!("Missing native Select data");
        };
        let state: Value = serde_json::from_str(text)?;
        let trigger = snapshot
            .unique_node_by_automation_id("trigger")
            .ok_or_else(|| anyhow::anyhow!("Missing actual Select trigger"))?;
        let b = trigger.bounds;
        if matches!(name.as_str(), "invalid-trigger" | "span-body")
            && matches!(op, "initial" | "outer-disabled")
        {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-select-fieldset-{style}-{mode}-{name}-{op}.png"
            ))?;
        }
        phases.push(json!({"op":op,"state":state,"trigger":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},"semantics":{"disabled":trigger.disabled,"focusable":trigger.focusable}}));
    }
    let reference_sha256 = format!(
        "{:x}",
        Sha256::digest(std::fs::read(
            "tests/fixtures/select-fieldset-browser.json"
        )?)
    );
    std::fs::write(
        format!("artifacts/native-select-fieldset-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"reference_sha256":reference_sha256,"capture_completed":true,"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
