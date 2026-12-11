//! Compare live visibility changes to the pinned browser's focus and selection.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use std::time::Duration;

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_SELECT_HIDDEN_ITEMS").is_some()
}

pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-hidden-items")
        .step("browser focus and value with hidden options", move |ui| {
            run(ui, style)
        })
}

async fn run(ui: UiAutomation, style: &str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_HIDDEN_ITEMS")?;
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-hidden-items-browser.json"
    ))?;
    let spec = reference
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["style"] == style && s["name"] == name.as_str())
        .context("missing hidden Select fixture")?;
    ui.wait_for_id("light-selected-trigger").visible().await?;
    ui.move_mouse((700., 450.)).await?;
    let actions = spec["actions"].as_array().unwrap();
    let steps = spec["steps"].as_array().unwrap();
    assert_eq!(actions.len(), steps.len());
    let mut results = Vec::with_capacity(steps.len());
    for (index, (action, expected)) in actions.iter().zip(steps).enumerate() {
        let operation = action[0].as_str().unwrap();
        let target = action[1].as_str().unwrap();
        let id = format!("light-selected-{target}");
        match operation {
            "focus" => ui.find_by_id(&id).await?.focus().await?,
            "hide" | "show" => {
                let property = action[2].as_str().unwrap();
                ui.invoke_command(format!("{id}.{operation}.{property}"))
                    .await?;
            }
            "key" => {
                ui.press_key(match target {
                    "ArrowDown" => Key::Named(NamedKey::ArrowDown),
                    "ArrowUp" => Key::Named(NamedKey::ArrowUp),
                    "End" => Key::Named(NamedKey::End),
                    "Home" => Key::Named(NamedKey::Home),
                    "Enter" => Key::Named(NamedKey::Enter),
                    key => Key::Character(key.into()),
                })
                .await?;
            }
            _ => anyhow::bail!("unknown hidden Select action {operation}"),
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let trigger = snapshot
            .unique_node_by_automation_id("light-selected-trigger")
            .unwrap();
        let focus = snapshot
            .nodes
            .iter()
            .find(|n| n.focused)
            .and_then(|n| n.automation_id.as_deref());
        assert_eq!(
            trigger.expanded,
            expected["open"].as_bool(),
            "{style}/{name} step {index} open"
        );
        let Some(AutomationValue::Text(display)) = trigger.value.as_ref() else {
            anyhow::bail!("{style}/{name} step {index} has no native trigger value");
        };
        assert_eq!(
            Some(display.as_str()),
            expected["display"].as_str(),
            "{style}/{name} step {index} value"
        );
        assert_eq!(
            focus,
            expected["focus"].as_str(),
            "{style}/{name} step {index} focus"
        );
        results.push(
            serde_json::json!({"open": trigger.expanded, "focus": focus, "display": display}),
        );
    }
    std::fs::write(
        format!("artifacts/native-select-hidden-items-{style}-{name}.json"),
        serde_json::to_string_pretty(&results)?,
    )?;
    println!("{style}/{name} matched {} browser steps", steps.len());
    Ok(())
}
