//! Replay the official default-Portal focus and keyboard sequences in a real native window.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use std::time::Duration;
fn test_id(name: &str) -> String {
    if matches!(name, "before" | "after") {
        format!("focus-{name}")
    } else {
        format!("light-selected-{name}")
    }
}
fn normalized(mut events: serde_json::Value) -> serde_json::Value {
    for event in events.as_array_mut().unwrap() {
        event["reason"] = event["reason"]
            .as_str()
            .unwrap()
            .replace('-', "")
            .to_lowercase()
            .into();
    }
    events
}
async fn action(ui: &UiAutomation, action: &serde_json::Value) -> anyhow::Result<()> {
    match action["type"].as_str().unwrap() {
        "focus" => {
            ui.find_by_id(test_id(action["target"].as_str().unwrap()))
                .await?
                .focus()
                .await?;
        }
        "click" => {
            ui.find_by_id(test_id(action["target"].as_str().unwrap()))
                .await?
                .click()
                .await?;
        }
        "outside" => ui.click((700., 450.), MouseButton::Left).await?,
        "wait" => std::thread::sleep(Duration::from_millis(action["ms"].as_u64().unwrap())),
        "resize" => {
            ui.resize_logical(
                u32::try_from(action["width"].as_u64().unwrap())?,
                u32::try_from(action["height"].as_u64().unwrap())?,
            )
            .await?;
        }
        "key" => {
            let name = action["key"].as_str().unwrap();
            let key = match name {
                "Tab" | "Shift+Tab" => Key::Named(NamedKey::Tab),
                "ArrowDown" => Key::Named(NamedKey::ArrowDown),
                "ArrowUp" => Key::Named(NamedKey::ArrowUp),
                "End" => Key::Named(NamedKey::End),
                "Escape" => Key::Named(NamedKey::Escape),
                "Enter" => Key::Named(NamedKey::Enter),
                "Space" => Key::Named(NamedKey::Space),
                _ => Key::Character(name.into()),
            };
            ui.set_modifiers(if name == "Shift+Tab" {
                ModifiersState::SHIFT
            } else {
                ModifiersState::empty()
            })
            .await?;
            ui.press_key(key).await?;
            ui.set_modifiers(ModifiersState::empty()).await?;
        }
        _ => anyhow::bail!("unknown focus action"),
    }
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(())
}
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-focus")
        .step("official focus, Tab and typeahead", move |ui| {
            run(ui, style)
        })
}
async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_FOCUS")?;
    let capture = std::env::var("SHADCN_SELECT_FOCUS_CAPTURE_STEP")
        .ok()
        .map(|v| v.parse::<usize>())
        .transpose()?;
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-focus-browser.json"
    ))?;
    let spec = reference
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["style"] == style && s["name"] == name)
        .unwrap();
    ui.wait_for_id("light-selected-trigger").visible().await?;
    let mut checkpoints = Vec::new();
    for (index, (input, expected)) in spec["actions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(spec["checkpoints"].as_array().unwrap())
        .enumerate()
    {
        action(&ui, input)
            .await
            .with_context(|| format!("{name} step {index}: {input}"))?;
        ui.wait_for_id("light-selected-trigger")
            .expanded(expected["open"].as_bool().unwrap())
            .await
            .with_context(|| format!("{name} step {index} open"))?;
        ui.wait_for_id("light-selected-trigger")
            .value(expected["display"].as_str().unwrap())
            .await
            .with_context(|| format!("{name} step {index} display"))?;
        if let Some(focused) = expected["focused"].as_str() {
            ui.wait_for_id(focused)
                .focused(true)
                .await
                .with_context(|| format!("{name} step {index} focus"))?;
        }
        let snapshot = ui.semantics_snapshot().await?;
        if let Some(expected_calls) = expected.get("focusCalls") {
            let actual_focus = snapshot
                .nodes
                .iter()
                .find(|node| node.focused)
                .and_then(|node| node.automation_id.as_deref());
            assert_eq!(
                actual_focus,
                expected["focused"].as_str(),
                "{name} step {index} focus owner"
            );
            let output = snapshot
                .unique_node_by_automation_id("focus-harness")
                .context("missing final focus fixture output")?;
            let Some(AutomationValue::Text(calls)) = &output.value else {
                anyhow::bail!("missing final focus resolver history");
            };
            let calls: serde_json::Value = serde_json::from_str(calls)?;
            assert_eq!(&calls, expected_calls, "{name} step {index} final focus");
        }
        let trigger = snapshot
            .unique_node_by_automation_id("light-selected-trigger")
            .unwrap();
        let Some(AutomationValue::Text(events)) = &snapshot
            .unique_node_by_automation_id("light-selected-case")
            .unwrap()
            .value
        else {
            anyhow::bail!("missing Select event history")
        };
        let events = normalized(serde_json::from_str(events)?);
        assert_eq!(
            events,
            normalized(expected["events"].clone()),
            "{style} {name} step {index}"
        );
        checkpoints.push(serde_json::json!({"open":trigger.expanded,"display":trigger.value.as_ref().map(|v|match v{AutomationValue::Text(text)=>text.clone(),_=>String::new()}),"focused":snapshot.nodes.iter().find(|n|n.focused).and_then(|n|n.automation_id.clone()),"events":events}));
        if capture == Some(index) {
            let prefix = format!("artifacts/native-select-focus-{style}-step-{index}");
            std::fs::write(
                format!("{prefix}.json"),
                serde_json::to_string_pretty(&crate::capture::metrics(&snapshot))?,
            )?;
            ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
            break;
        }
    }
    let suffix = capture.map_or_else(String::new, |index| format!("-capture-{index}"));
    std::fs::write(
        format!("artifacts/native-select-focus-{style}-{name}{suffix}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"name":name,"checkpoints":checkpoints,"all_assertions_completed":checkpoints.len()==spec["actions"].as_array().unwrap().len(),"capture_step":capture}),
        )?,
    )?;
    Ok(())
}
