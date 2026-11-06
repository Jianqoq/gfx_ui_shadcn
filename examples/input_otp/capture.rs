use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    clipboard,
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use std::time::Duration;

async fn key(ui: &UiAutomation, name: NamedKey) -> anyhow::Result<()> {
    ui.press_key(Key::Named(name)).await?;
    Ok(())
}

async fn shortcut(ui: &UiAutomation, name: Key, modifiers: ModifiersState) -> anyhow::Result<()> {
    ui.set_modifiers(modifiers).await?;
    let result = ui.press_key(name).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    result?;
    Ok(())
}

async fn paste(ui: &UiAutomation, text: &str) -> anyhow::Result<()> {
    let saved = clipboard::get_text().ok();
    clipboard::set_text(text.to_owned())?;
    let result = shortcut(ui, Key::Character("v".into()), ModifiersState::CONTROL).await;
    if let Some(saved) = saved {
        clipboard::set_text(saved)?;
    }
    result
}

async fn record(
    ui: &UiAutomation,
    phase: &str,
    capture: bool,
    phases: &mut Vec<Value>,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("otp.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let input = snapshot
        .unique_node_by_automation_id("otp")
        .ok_or_else(|| anyhow::anyhow!("Missing OTP field"))?;
    let controls: Vec<_> = snapshot
        .nodes
        .iter()
        .filter(|node| node.role == SemanticRole::TextField)
        .collect();
    anyhow::ensure!(
        controls.len() == 1 && input.required == Some(true),
        "OTP must expose one required field"
    );
    anyhow::ensure!(
        snapshot
            .nodes
            .iter()
            .any(|node| node.role == SemanticRole::Separator),
        "Missing separator role"
    );
    let Some(AutomationValue::Text(report)) = snapshot
        .unique_node_by_automation_id("fixture")
        .and_then(|node| node.value.as_ref())
    else {
        anyhow::bail!("Missing OTP fixture readout");
    };
    let mut value: Value = serde_json::from_str(report)?;
    value["phase"] = json!(phase);
    value["semanticFocused"] = json!(input.focused);
    value["semanticEditable"] = json!(input.value_settable);
    if capture {
        let (style, mode) = super::choice();
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-input-otp-{style}-{mode}-{phase}.png"
        ))?;
    }
    phases.push(value);
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("otp").visible().await?;
    let (style, mode) = super::choice();
    let mut phases = Vec::new();
    record(&ui, "empty", true, &mut phases).await?;
    key(&ui, NamedKey::Tab).await?;
    record(&ui, "focus", true, &mut phases).await?;
    for digit in "12".chars() {
        ui.type_text(digit.to_string()).await?;
    }
    record(&ui, "partial", true, &mut phases).await?;
    ui.type_text("x").await?;
    record(&ui, "reject-character", false, &mut phases).await?;
    for digit in "3456".chars() {
        ui.type_text(digit.to_string()).await?;
    }
    record(&ui, "complete", true, &mut phases).await?;
    key(&ui, NamedKey::ArrowLeft).await?;
    record(&ui, "left", false, &mut phases).await?;
    shortcut(&ui, Key::Named(NamedKey::ArrowLeft), ModifiersState::SHIFT).await?;
    record(&ui, "shift-left", false, &mut phases).await?;
    key(&ui, NamedKey::Backspace).await?;
    record(&ui, "delete-selection", false, &mut phases).await?;
    shortcut(&ui, Key::Character("a".into()), ModifiersState::CONTROL).await?;
    paste(&ui, "987654321").await?;
    record(&ui, "paste-limited", false, &mut phases).await?;
    key(&ui, NamedKey::Home).await?;
    paste(&ui, "Z").await?;
    record(&ui, "reject-paste", false, &mut phases).await?;
    ui.invoke_command("otp.transform").await?;
    paste(&ui, "12-34").await?;
    record(&ui, "paste-transformed", false, &mut phases).await?;
    paste(&ui, "1").await?;
    record(&ui, "paste-same-value", false, &mut phases).await?;
    key(&ui, NamedKey::Home).await?;
    paste(&ui, "5\n6").await?;
    record(&ui, "paste-newline", false, &mut phases).await?;
    ui.find_by_id("outside").await?.click().await?;
    record(&ui, "blur", false, &mut phases).await?;
    let slot = if style == "vega" { 36.0 } else { 32.0 };
    for (phase, x) in [
        ("click-second-slot", 24.0 + slot + 16.0),
        ("click-left-edge", 25.0),
        ("click-near-start", 36.0),
        ("click-past-text", 50.0),
    ] {
        ui.click((x, 40.0), MouseButton::Left).await?;
        record(&ui, phase, false, &mut phases).await?;
    }
    ui.drag((25.0, 40.0), (60.0, 40.0), 6).await?;
    record(&ui, "drag-selection", false, &mut phases).await?;
    ui.invoke_command("otp.short").await?;
    record(&ui, "external-partial", false, &mut phases).await?;
    ui.invoke_command("otp.full").await?;
    record(&ui, "external-complete", false, &mut phases).await?;
    key(&ui, NamedKey::Enter).await?;
    anyhow::ensure!(
        phases.last().unwrap()["value"] == "701234",
        "OTP state diverged before Enter"
    );
    ui.invoke_command("otp.invalid").await?;
    record(&ui, "invalid", true, &mut phases).await?;
    anyhow::ensure!(
        phases.last().unwrap()["submissions"] == json!(["701234"]),
        "Enter must submit through the shared form"
    );
    ui.invoke_command("otp.read-only").await?;
    key(&ui, NamedKey::Backspace).await?;
    record(&ui, "read-only", false, &mut phases).await?;
    ui.invoke_command("otp.disabled").await?;
    record(&ui, "disabled", true, &mut phases).await?;
    std::fs::write(
        format!("artifacts/native-input-otp-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({ "style": style, "mode": mode, "phases": phases }))?
            + "\n",
    )?;
    Ok(())
}
