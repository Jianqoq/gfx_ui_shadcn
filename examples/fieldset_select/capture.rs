//! Read the actual native component model and Core capabilities after each source operation.
use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/fieldset-select-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode && r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing official FieldSet/NativeSelect scene"))?;
    ui.wait_for_id("body").visible().await?;
    ui.move_mouse((580., 580.)).await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("fieldset.{op}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot
            .unique_node_by_automation_id("fieldset-case")
            .ok_or_else(|| anyhow::anyhow!("Missing native FieldSet readout"))?;
        let Some(AutomationValue::Text(text)) = &status.value else {
            anyhow::bail!("Missing native FieldSet data");
        };
        let mut state: Value = serde_json::from_str(text)?;
        let mut boxes = serde_json::Map::new();
        for control in state["controls"].as_array_mut().unwrap() {
            let id = control["name"].as_str().unwrap().to_owned();
            let node = snapshot
                .unique_node_by_automation_id(&id)
                .ok_or_else(|| anyhow::anyhow!("Missing native select {id}"))?;
            // These are the real Core capabilities; the model's inherited input flag is also
            // read independently, so an ancestor hit gate cannot make this acceptance pass.
            let b = node.bounds;
            boxes.insert(
                id.clone(),
                json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height}),
            );
            control["nativeDisabled"] = json!(node.disabled);
            control["nativeFocusable"] = json!(node.focusable);
        }
        let frame = if phase["frame"].is_string() {
            let path = format!("artifacts/native-fieldset-select-{style}-{mode}-{name}-{op}.png");
            ui.screenshot_full().await?.save(&path)?;
            Some(path)
        } else {
            None
        };
        phases.push(json!({"op":op,"frame":frame,"state":state,"boxes":boxes}));
    }
    let reference_sha256 = format!(
        "{:x}",
        Sha256::digest(std::fs::read(
            "tests/fixtures/fieldset-select-browser.json"
        )?)
    );
    std::fs::write(
        format!("artifacts/native-fieldset-select-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,
            "reference_sha256":reference_sha256,"full_component_parity":false
        }))?,
    )?;
    Ok(())
}
