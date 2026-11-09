//! Snapshot only the actual retained widgets; no expected state enters native output.
use crate::{choice, fixture};
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationSelector, UiAutomation},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("status")
        .ok_or_else(|| anyhow::anyhow!("Missing native status"))?;
    let Some(AutomationValue::Text(text)) = &node.value else {
        anyhow::bail!("Missing actual native state")
    };
    fixture::project(&snapshot, serde_json::from_str(text)?)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/slider-accessibility-cases.json"
    ))?;
    let spec = cases.iter().find(|s| s["name"] == name).unwrap();
    ui.wait_for_id("scene").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let initial = ui.semantics_snapshot().await?;
    if initial
        .nodes
        .iter()
        .any(|n| n.role == SemanticRole::Slider && n.focusable)
    {
        ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(0))
            .await?
            .focus()
            .await?;
    }
    let mut phases = Vec::new();
    for (index, op) in std::iter::once(json!({"label":"initial"}))
        .chain(spec["changes"].as_array().unwrap().iter().cloned())
        .enumerate()
    {
        if index > 0 {
            ui.invoke_command(format!("slider-accessibility.patch.{}", index - 1))
                .await?;
        }
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let label = op["label"].as_str().unwrap();
        let frame =
            format!("artifacts/native-slider-accessibility-{style}-{mode}-{name}-{label}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":label,"frame":frame,"state":read(&ui).await?}));
    }
    let exe = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!("artifacts/native-slider-accessibility-{style}-{mode}-{name}.json"),
        serde_json::to_vec_pretty(&json!({
         "style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"full_component_parity":false,
         "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../../tests/fixtures/slider-accessibility-browser.json"))),
         "native_executable_sha256":format!("{:x}",Sha256::digest(exe)),
        }))?,
    )?;
    Ok(())
}
