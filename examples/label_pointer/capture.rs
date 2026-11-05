use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn idle(ui: &UiAutomation) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    if !snapshot
        .nodes
        .iter()
        .any(|n| n.focused && n.role == SemanticRole::TextField)
    {
        ui.wait_until_idle(Duration::from_secs(3)).await?;
    }
    Ok(())
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    idle(ui).await?;
    ui.invoke_command("label-pointer.read").await?;
    idle(ui).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let root = snapshot
        .unique_node_by_automation_id("label-pointer-case")
        .ok_or_else(|| anyhow::anyhow!("Missing native Label readout"))?;
    let Some(AutomationValue::Text(text)) = &root.value else {
        anyhow::bail!("Missing native Label value")
    };
    let mut state: Value = serde_json::from_str(text)?;
    let mut focused = Value::Null;
    for control in state["controls"].as_array_mut().unwrap() {
        let name = control["name"].as_str().unwrap().to_owned();
        let node = snapshot
            .unique_node_by_automation_id(&name)
            .ok_or_else(|| anyhow::anyhow!("Missing native {name}"))?;
        anyhow::ensure!(
            control["disabled"] == node.disabled,
            "Raw/semantic disability differs for {name}"
        );
        control["focusable"] = json!(node.focusable);
        if node.focused {
            focused = json!(name);
        }
    }
    state.as_object_mut().unwrap().remove("cursor");
    state["focused"] = focused;
    Ok(state)
}
async fn click(ui: &UiAutomation, name: &str) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    let b = snapshot
        .unique_node_by_automation_id(name)
        .ok_or_else(|| anyhow::anyhow!("Missing pointer target {name}"))?
        .bounds;
    ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
        .await?;
    idle(ui).await
}
async fn current_cursor(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("label-pointer.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("label-pointer-case")
        .unwrap();
    let Some(AutomationValue::Text(text)) = &node.value else {
        anyhow::bail!("Missing cursor readout")
    };
    let state: Value = serde_json::from_str(text)?;
    Ok(state["cursor"].clone())
}
async fn stationary(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let b = snapshot
        .unique_node_by_automation_id("peer-caption")
        .unwrap()
        .bounds;
    ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2.))
        .await?;
    let mut readings = Vec::new();
    for (peer, op) in [
        (false, "restored"),
        (true, "peer-disabled"),
        (false, "restored"),
    ] {
        ui.invoke_command(format!("label-pointer.{op}")).await?;
        idle(ui).await?;
        readings.push(json!({"peer":peer,"cursor":current_cursor(ui).await?}));
    }
    Ok(json!(readings))
}
async fn cursors(ui: &UiAutomation) -> anyhow::Result<Value> {
    let mut readings = Vec::new();
    for name in ["caption", "plain", "override", "peer-caption", "peer"] {
        let snapshot = ui.semantics_snapshot().await?;
        let b = snapshot
            .unique_node_by_automation_id(name)
            .ok_or_else(|| anyhow::anyhow!("Missing native cursor target {name}"))?
            .bounds;
        ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2.))
            .await?;
        readings.push(json!({"name":name,"cursor":current_cursor(ui).await?}));
    }
    Ok(json!(readings))
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/label-pointer-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing official Label pointer case"))?;
    ui.wait_for_id("plain").visible().await?;
    idle(&ui).await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("label-pointer.{op}")).await?;
        idle(&ui).await?;
        for name in ["plain", "override", "peer", "portal"] {
            click(&ui, name).await?;
        }
        phases.push(json!({"op":op,"state":read(&ui).await?,"cursors":cursors(&ui).await?}));
    }
    click(&ui, "target").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("plain").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.move_mouse((680., 580.)).await?;
    idle(&ui).await?;
    let keyboard = json!({"state":read(&ui).await?});
    let snapshot = ui.semantics_snapshot().await?;
    let mut swatches = serde_json::Map::new();
    for name in ["group-swatch", "portal-swatch"] {
        let b = snapshot
            .unique_node_by_automation_id(name)
            .ok_or_else(|| anyhow::anyhow!("Missing paint sample {name}"))?
            .bounds;
        swatches.insert(
            name.to_owned(),
            json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height}),
        );
    }
    let frame = format!("artifacts/native-label-pointer-{style}-{mode}-default.png");
    ui.screenshot_full().await?.save(&frame)?;
    std::fs::write(
        format!("artifacts/native-label-pointer-{style}-{mode}-default.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":"default","phases":phases,"keyboard":keyboard,"stationary":stationary(&ui).await?,"swatches":swatches,"frame":frame,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/label-pointer-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
