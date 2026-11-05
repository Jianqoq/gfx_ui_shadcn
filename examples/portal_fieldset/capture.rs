use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("portal.read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let root = snapshot
        .unique_node_by_automation_id("portal-case")
        .ok_or_else(|| anyhow::anyhow!("Missing native portal readout"))?;
    let Some(AutomationValue::Text(text)) = &root.value else {
        anyhow::bail!("Missing native portal scope value");
    };
    let mut state: Value = serde_json::from_str(text)?;
    for control in state["controls"].as_array_mut().unwrap() {
        let name = control["name"].as_str().unwrap().to_owned();
        let node = snapshot
            .unique_node_by_automation_id(&name)
            .ok_or_else(|| anyhow::anyhow!("Missing native control {name}"))?;
        control["nativeDisabled"] = json!(node.disabled);
        control["focusable"] = json!(node.focusable);
    }
    state["controls"]
        .as_array_mut()
        .unwrap()
        .sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Ok(state)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/portal-fieldset-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode && r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing official portal scene"))?;
    ui.wait_for_id("body-input").visible().await?;
    ui.move_mouse((680., 800.)).await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("portal.{op}")).await?;
        phases.push(json!({"op":op,"state":read(&ui).await?}));
    }
    let mut actions = Vec::new();
    for action in report["actions"].as_array().unwrap() {
        let action = action["action"].as_str().unwrap();
        if action == "checkbox-space" {
            ui.press_key(Key::Named(NamedKey::Space)).await?;
        } else {
            let id = match action {
                "span" => "outside-span",
                "portal" => "plain-button",
                "checkbox-pointer" => "outside-checkbox",
                _ => anyhow::bail!("Unknown pointer action: {action}"),
            };
            ui.find_by_id(id).await?.click().await?;
        }
        actions.push(json!({"action":action,"state":read(&ui).await?}));
        if action == "checkbox-pointer" {
            ui.wait_for_id("outside-checkbox").focused(true).await?;
        }
    }
    ui.move_mouse((680., 800.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let frame = format!("artifacts/native-portal-fieldset-{style}-{mode}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    std::fs::write(
        format!("artifacts/native-portal-fieldset-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"actions":actions,"frame":frame,"capture_completed":true,
        "reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/portal-fieldset-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
