use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    clipboard,
    input::{Ime, Key, ModifiersState, MouseButton, NamedKey},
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
    clipboard::set_text(text.to_owned())?;
    shortcut(ui, Key::Character("v".into()), ModifiersState::CONTROL).await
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
    value["placeholder"] = json!(input.placeholder);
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

pub async fn run_ime(ui: UiAutomation) -> anyhow::Result<()> {
    let reference: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/input-otp-ime-browser.json"
    ))?;
    let (style, mode) = super::choice();
    let profile = reference["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing Input OTP composition profile"))?;
    ui.wait_for_id("otp").visible().await?;
    let mut phases = Vec::new();
    for expected in profile["states"].as_array().unwrap() {
        let phase = expected["phase"].as_str().unwrap();
        let candidate = expected["text"].as_str().unwrap_or_default();
        match expected["op"].as_str().unwrap() {
            "focus" => key(&ui, NamedKey::Tab).await?,
            "preedit" => {
                ui.ime(Ime::Preedit(
                    candidate.to_owned(),
                    Some((candidate.len(), candidate.len())),
                ))
                .await?
            }
            "commit" => ui.ime(Ime::Commit(candidate.to_owned())).await?,
            op => anyhow::bail!("Unknown Input OTP composition operation {op}"),
        }
        record(
            &ui,
            &format!("ime-{phase}"),
            matches!(phase, "invalid-preedit" | "digit-update" | "length-bound"),
            &mut phases,
        )
        .await?;
        let actual = phases.last().unwrap();
        for field in ["selection", "slots", "active", "caret", "submitted"] {
            anyhow::ensure!(
                actual[field] == expected[field],
                "{style} {mode} {phase} {field}: expected {}, got {}",
                expected[field],
                actual[field]
            );
        }
        anyhow::ensure!(
            actual["semanticFocused"] == expected["focused"],
            "{phase} lost native focus"
        );
        let input = ui.find_by_id("otp").await?.snapshot().await?;
        anyhow::ensure!(
            matches!(input.value, Some(AutomationValue::Text(ref text)) if expected["value"] == text.as_str()),
            "{phase} accessibility value differs from the projected browser value"
        );
    }
    let preview = phases.last().unwrap();
    anyhow::ensure!(
        preview["changes"] == json!(["345"]) && preview["completions"] == json!([]),
        "Native change and completion must wait for commit"
    );
    ui.ime(Ime::Commit("67890".to_owned())).await?;
    record(&ui, "ime-full-commit", false, &mut phases).await?;
    let commit = phases.last().unwrap();
    anyhow::ensure!(
        commit["value"] == "345678"
            && commit["changes"] == json!(["345", "345678"])
            && commit["completions"] == json!(["345678"]),
        "Invalid bounded commit: {commit}"
    );
    shortcut(&ui, Key::Character("z".into()), ModifiersState::CONTROL).await?;
    record(&ui, "ime-undo", false, &mut phases).await?;
    anyhow::ensure!(
        phases.last().unwrap()["value"] == "345",
        "Undo must restore the pre-composition value"
    );
    std::fs::write(
        format!("artifacts/input-otp-ime/native-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&phases)?,
    )?;
    println!("Input OTP matched 10 browser composition states for {style} {mode}");
    Ok(())
}
