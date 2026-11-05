use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn idle(ui: &UiAutomation) -> anyhow::Result<()> {
    // A focused editor intentionally keeps its caret clock running. Read the committed
    // focus/state without waiting for that repeating clock; final paint is captured
    // after Tab reaches the button, where the ordinary presented-idle barrier applies.
    let snapshot = ui.semantics_snapshot().await?;
    if snapshot.nodes.iter().any(|node| {
        node.focused && node.role == gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::TextField
    }) {
        return Ok(());
    }
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(())
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    idle(ui).await?;
    ui.invoke_command("field-label.read").await?;
    idle(ui).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let root = snapshot
        .unique_node_by_automation_id("field-label-case")
        .ok_or_else(|| anyhow::anyhow!("Missing FieldLabel readout"))?;
    let Some(AutomationValue::Text(text)) = &root.value else {
        anyhow::bail!("Missing FieldLabel value")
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
            "{name} has mismatched raw/inherited disability"
        );
        control["focusable"] = json!(node.focusable);
        if node.focused {
            focused = json!(name);
        }
    }
    state["focused"] = focused;
    Ok(state)
}
async fn click(ui: &UiAutomation, name: &str) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id(name)
        .ok_or_else(|| anyhow::anyhow!("Missing raw pointer target {name}"))?;
    let b = node.bounds;
    ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
        .await?;
    idle(ui).await
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/field-label-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode && r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing official FieldLabel case"))?;
    ui.wait_for_id("target").visible().await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("field-label.{op}")).await?;
        idle(&ui).await?;
        click(&ui, "caption").await?;
        let caption_focus = read(&ui).await?["focused"].clone();
        click(&ui, "embedded").await?;
        phases.push(json!({"op":op,"captionFocus":caption_focus,"state":read(&ui).await?}));
    }
    ui.invoke_command("field-label.data-disabled").await?;
    click(&ui, "target").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("embedded").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.move_mouse((580., 580.)).await?;
    idle(&ui).await?;
    let keyboard = json!({"state":read(&ui).await?});
    let snapshot = ui.semantics_snapshot().await?;
    let label = snapshot
        .unique_node_by_automation_id("label")
        .ok_or_else(|| anyhow::anyhow!("Missing label bounds"))?
        .bounds;
    let frame = format!("artifacts/native-field-label-{style}-{mode}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    std::fs::write(
        format!("artifacts/native-field-label-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"keyboard":keyboard,"frame":frame,"labelBox":{"x":label.x,"y":label.y,"width":label.width,"height":label.height},"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/field-label-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
