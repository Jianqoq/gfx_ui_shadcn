//! Observe real-window native input availability, actual root capabilities and published semantics.
use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/radio-fieldset-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode && r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing official Radio/FieldSet scene"))?;
    for id in ["radio-a", "radio-b", "radio-c"] {
        ui.wait_for_id(id).visible().await?;
    }
    ui.move_mouse((390., 290.)).await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        if let Some(value) = op.strip_prefix("click-") {
            let snapshot = ui.semantics_snapshot().await?;
            let id = format!("radio-{value}");
            let node = snapshot
                .unique_node_by_automation_id(&id)
                .ok_or_else(|| anyhow::anyhow!("Missing click target {id}"))?;
            let b = node.bounds;
            ui.click(
                (b.x + b.width / 2., b.y + b.height / 2.),
                gfx_ui_shadcn::gfx_ui::input::MouseButton::Left,
            )
            .await?;
        } else {
            ui.invoke_command(format!("radio-fieldset.{op}")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        // A property-only change need not run a layout prepare hook. Read current models
        // explicitly after the input/scope changes, rather than trusting a cached demo label.
        ui.invoke_command("radio-fieldset.read").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot
            .unique_node_by_automation_id("radio-fieldset-case")
            .ok_or_else(|| anyhow::anyhow!("Missing Radio/FieldSet native readout"))?;
        let Some(AutomationValue::Text(text)) = &status.value else {
            anyhow::bail!("Missing Radio/FieldSet state");
        };
        let state: Value = serde_json::from_str(text)?;
        let mut roots = serde_json::Map::new();
        for control in state["controls"].as_array().unwrap() {
            let value = control["value"].as_str().unwrap();
            let id = format!("radio-{value}");
            let node = snapshot
                .unique_node_by_automation_id(&id)
                .ok_or_else(|| anyhow::anyhow!("Missing native radio {value}"))?;
            anyhow::ensure!(
                node.checked == control["checked"].as_bool(),
                "Radio {value} Core selection did not follow its current model: {name}/{op}"
            );
            let b = node.bounds;
            roots.insert(value.to_owned(),json!({"checked":node.checked,"disabled":node.disabled,"focusable":node.focusable,"x":b.x,"y":b.y,"width":b.width,"height":b.height}));
        }
        if matches!(name.as_str(), "span-split" | "button-body")
            && matches!(op, "initial" | "outer-disabled")
        {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-radio-fieldset-{style}-{mode}-{name}-{op}.png"
            ))?;
        }
        phases.push(json!({"op":op,"state":state,"roots":roots}));
    }
    let reference_sha256 = format!(
        "{:x}",
        Sha256::digest(std::fs::read("tests/fixtures/radio-fieldset-browser.json")?)
    );
    std::fs::write(
        format!("artifacts/native-radio-fieldset-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"reference_sha256":reference_sha256,"capture_completed":true,"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
