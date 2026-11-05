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
    ui.invoke_command("field.read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let root = snapshot
        .unique_node_by_automation_id("field-case")
        .ok_or_else(|| anyhow::anyhow!("Missing native Field readout"))?;
    let Some(AutomationValue::Text(text)) = &root.value else {
        anyhow::bail!("Missing native Field value");
    };
    let mut state: Value = serde_json::from_str(text)?;
    for control in state["controls"].as_array_mut().unwrap() {
        let name = control["name"].as_str().unwrap().to_owned();
        let node = snapshot
            .unique_node_by_automation_id(&name)
            .ok_or_else(|| anyhow::anyhow!("Missing native Field control {name}"))?;
        control["focusable"] = json!(node.focusable);
        anyhow::ensure!(
            control["disabled"] == node.disabled,
            "Raw and inherited {name} availability differ"
        );
    }
    Ok(state)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/field-metadata-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == style && r["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing official Field case"))?;
    ui.wait_for_id("input").visible().await?;
    let mut phases = Vec::new();
    for phase in report["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        ui.invoke_command(format!("field.{op}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        // Raw pointer input must also attempt disabled targets. The semantic click helper
        // intentionally rejects them, so it cannot prove native input suppression.
        let snapshot = ui.semantics_snapshot().await?;
        for name in ["button", "span", "nested-button"] {
            let node = snapshot
                .unique_node_by_automation_id(name)
                .ok_or_else(|| anyhow::anyhow!("Missing pointer target {name}"))?;
            let b = node.bounds;
            ui.click(
                (b.x + b.width / 2., b.y + b.height / 2.),
                gfx_ui_shadcn::gfx_ui::input::MouseButton::Left,
            )
            .await?;
        }
        phases.push(json!({"op":op,"state":read(&ui).await?}));
    }
    ui.invoke_command("field.data-disabled").await?;
    ui.find_by_id("input").await?.click().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("button").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    let keyboard = json!({"focus":"button","state":read(&ui).await?});
    ui.move_mouse((580., 580.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let frame = format!("artifacts/native-field-metadata-{style}-{mode}-default.png");
    ui.screenshot_full().await?.save(&frame)?;
    std::fs::write(
        format!("artifacts/native-field-metadata-{style}-{mode}-default.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":"default","phases":phases,"keyboard":keyboard,"frame":frame,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/field-metadata-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
