//! Read actual native geometry and numeric semantics after every published property change.
use super::*;
use gfx_ui::{
    automation::UiAutomation,
    semantics::{AutomationBounds, AutomationValue, SemanticRole},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::Duration;
fn bounds(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let mut result = json!({});
    for id in ["slider", "control", "track", "range"] {
        let node = snapshot
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("Missing native {id}"))?;
        result[if id == "slider" { "root" } else { id }] = bounds(node.bounds);
    }
    result["thumbs"]=Value::Array(snapshot.nodes.iter().filter(|n|n.role==SemanticRole::Slider).map(|n|json!({"box":bounds(n.bounds),"now":match n.value {Some(AutomationValue::Number(value))=>Some(value),_=>None}})).collect());
    Ok(result)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/slider-lifecycle-cases.json"
    ))?;
    let case = cases
        .iter()
        .find(|s| s["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing lifecycle case"))?;
    ui.wait_for_id("scene").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    let mut phases = Vec::new();
    for op in std::iter::once("initial").chain(
        case["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["label"].as_str().unwrap()),
    ) {
        if op != "initial" {
            ui.invoke_command("slider-lifecycle.next").await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        if ["late-pair", "mixed-zero"].contains(&name.as_str())
            && Some(op)
                == case["changes"]
                    .as_array()
                    .unwrap()
                    .last()
                    .and_then(|c| c["label"].as_str())
        {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-slider-lifecycle-{style}-{mode}-{name}-{op}.png"
            ))?;
        }
        phases.push(json!({"op":op,"state":read(&ui).await?}));
    }
    let hash = format!(
        "{:x}",
        Sha256::digest(std::fs::read(
            "tests/fixtures/slider-lifecycle-browser.json"
        )?)
    );
    std::fs::write(
        format!("artifacts/native-slider-lifecycle-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"reference_sha256":hash,"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
