//! Observe actual native Form reads and platform interactions; never synthesize expected values.
use super::*;
use gfx_ui::{
    automation::{AutomationSelector, UiAutomation},
    input::{Key, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let status = snapshot
        .unique_node_by_automation_id("status")
        .ok_or_else(|| anyhow::anyhow!("Missing native form readout"))?;
    let Some(AutomationValue::Text(text)) = &status.value else {
        anyhow::bail!("Missing form readout value")
    };
    let mut result: Value = serde_json::from_str(text)?;
    result["thumb_values"] = Value::Array(
        snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| match n.value {
                Some(AutomationValue::Number(v)) => json!(v),
                _ => Value::Null,
            })
            .collect(),
    );
    Ok(result)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, name) = choice();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../tests/fixtures/slider-form-cases.json"))?;
    let spec = cases
        .iter()
        .find(|s| s["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing form case"))?;
    let mut phases = Vec::new();
    ui.wait_for_id("slider").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    for op in [
        "initial",
        "right",
        "reset",
        "rename",
        "disabled",
        "reset-disabled",
        "enabled",
        "other",
        "reset-other",
        "primary",
        "step-update",
    ] {
        if op == "right" && spec["disabled"] != true {
            let thumbs = ui
                .semantics_snapshot()
                .await?
                .nodes
                .into_iter()
                .filter(|n| n.role == SemanticRole::Slider)
                .count();
            if thumbs != 0 {
                ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(0))
                    .await?
                    .focus()
                    .await?;
                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            }
        } else if op.starts_with("reset") {
            ui.find_by_id("reset").await?.click().await?;
        } else if op != "initial" && op != "right" {
            ui.invoke_command(format!("slider-form.{op}")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = if name == "array" && matches!(op, "initial" | "reset") {
            let frame = format!("artifacts/native-slider-form-{style}-{name}-{op}.png");
            ui.screenshot_full().await?.save(&frame)?;
            Some(frame)
        } else {
            None
        };
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    let hash = format!(
        "{:x}",
        Sha256::digest(std::fs::read("tests/fixtures/slider-form-browser.json")?)
    );
    std::fs::write(
        format!("artifacts/native-slider-form-{style}-{name}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"name":name,"phases":phases,"capture_completed":true,"reference_sha256":hash,
            "scope":["actual native form entries and constraints","current input values","raw thumb semantics","controlled state and callbacks","native reset and form-owner transfer"],
            "full_component_parity":false
        }))?,
    )?;
    Ok(())
}
