use anyhow::{Context, ensure};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::{SemanticPopup, SemanticRole},
};
use serde_json::Value;
use std::time::Duration;

pub fn profile() -> Option<String> {
    std::env::var("SHADCN_COMBOBOX_DISCLOSURE_CASE").ok()
}

pub async fn replay(ui: UiAutomation, kind: &str) -> anyhow::Result<()> {
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/combobox-disclosure-browser.json"
    ))?;
    ui.find_by_id("sentinel").await?.focus().await?;
    for expected in source[kind]
        .as_array()
        .context("official disclosure case")?
    {
        let action = expected["action"].as_str().context("disclosure action")?;
        match action {
            "initial" => {}
            "open" => ui.find_by_id("trigger").await?.click().await?,
            "tab-to-editor" | "tab-to-disclosure" | "tab-to-open-disclosure" => {
                ui.press_key(Key::Named(NamedKey::Tab)).await?
            }
            "disclosure-down-opens" | "disclosure-down-closes" => {
                let button = ui.find_by_name("Show options").await?.snapshot().await?;
                ui.mouse_down_at(
                    button.bounds.center().context("disclosure bounds")?,
                    MouseButton::Left,
                )
                .await?;
            }
            "disclosure-up-stays-open" | "disclosure-up-stays-closed" => {
                ui.mouse_up(MouseButton::Left).await?;
            }
            "arrow-refocuses-editor" | "arrow-opens-editor" => {
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?
            }
            "invalid" => ui.invoke_command("validation.report").await?,
            "enter-on-disclosure" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            _ => anyhow::bail!("unexpected disclosure action {action}"),
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let scene = ui.semantics_snapshot().await?;
        let focus = scene
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| {
                if node.name.as_deref() == Some("Show options") {
                    Some("input-group-button")
                } else {
                    node.automation_id.as_deref()
                }
            });
        ensure!(
            focus == expected["focus"].as_str(),
            "{kind} {action}: focus {focus:?}"
        );
        let button = scene
            .nodes
            .iter()
            .find(|node| node.visible && node.name.as_deref() == Some("Show options"));
        let state = &expected["button"];
        let Some(button) = button else {
            ensure!(state.is_null(), "{kind} {action}: disclosure missing");
            continue;
        };
        let role = if state["role"] == "combobox" {
            SemanticRole::ComboBox
        } else {
            SemanticRole::Button
        };
        let popup = if state["popup"] == "dialog" {
            SemanticPopup::Dialog
        } else {
            SemanticPopup::ListBox
        };
        ensure!(
            button.role == role,
            "{kind} {action}: role {:?}",
            button.role
        );
        ensure!(
            button.has_popup == Some(popup),
            "{kind} {action}: popup {:?}",
            button.has_popup
        );
        ensure!(
            button.expanded == state["expanded"].as_bool(),
            "{kind} {action}: expanded {:?}",
            button.expanded
        );
        ensure!(
            button.required == (state["required"] == "true").then_some(true),
            "{kind} {action}: required {:?}",
            button.required
        );
        let controls: Vec<_> = button
            .controls
            .iter()
            .filter_map(|id| scene.node(*id))
            .map(|node| node.role)
            .collect();
        let expected_controls = match state["controls"].as_str() {
            Some("combobox-list") => vec![SemanticRole::ListBox],
            Some("combobox-content") => vec![SemanticRole::Dialog],
            _ => vec![],
        };
        ensure!(
            controls == expected_controls,
            "{kind} {action}: controls {controls:?}"
        );
    }
    println!("{kind}: native disclosure semantics and keyboard match the official browser");
    Ok(())
}
