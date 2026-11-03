//! Real window keyboard, focus and popup selectedness through the official browser trace.
use super::*;
use gfx_ui::semantics::{AutomationSnapshot, SemanticRole};
pub fn scene() -> anyhow::Result<Option<Value>> {
    let Ok(name) = std::env::var("SHADCN_NATIVE_POPUP") else {
        return Ok(None);
    };
    let oracle: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/native-select-popup-browser.json"
    ))?;
    Ok(Some(
        oracle["reports"]
            .as_array()
            .unwrap()
            .iter()
            .chain(oracle["mutation_reports"].as_array().unwrap())
            .find(|r| r["name"] == name)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("Unknown popup trace {name}"))?,
    ))
}
fn active(snapshot: &AutomationSnapshot) -> Option<&str> {
    snapshot
        .nodes
        .iter()
        .find(|n| n.role == SemanticRole::MenuListPopup)
        .and_then(|n| n.active_descendant)
        .and_then(|id| snapshot.nodes.iter().find(|n| n.id == id))
        .and_then(|n| n.automation_id.as_deref())
}
pub async fn capture(ui: &UiAutomation, scene: &Value) -> anyhow::Result<()> {
    let name = scene["name"].as_str().unwrap();
    ui.wait_for_id("select").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    if scene["spec"]["disabled"] != true {
        ui.find_by_id("select").await?.focus().await?;
    }
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let mut phases = Vec::new();
    for (index, phase) in scene["phases"].as_array().unwrap().iter().enumerate() {
        let op = phase["op"].as_str().unwrap();
        match op {
            "initial" => {}
            "focus" => ui.find_by_id("select").await?.focus().await?,
            "disable-owner" | "multiple-owner" | "disable-b" | "remove-b" | "value-c"
            | "value-a" => {
                ui.find_by_id("case")
                    .await?
                    .set_value(AutomationValue::Text(op.into()))
                    .await?
            }
            "outside" => {
                ui.click((700., 400.), gfx_ui::input::MouseButton::Left)
                    .await?
            }
            "blur" => ui.find_by_id("focus-sink").await?.focus().await?,
            _ => {
                let (key, modifiers) = parse_key(op);
                ui.set_modifiers(modifiers).await?;
                ui.press_key(key).await?;
                ui.set_modifiers(ModifiersState::empty()).await?;
            }
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let control = snapshot.unique_node_by_automation_id("select").unwrap();
        let actual = read(ui).await?;
        let caption = match control.value.as_ref() {
            Some(AutomationValue::Text(value)) => value.clone(),
            _ => String::new(),
        };
        let state = json!({"value":actual["value"],"index":actual["index"],"values":actual["values"],"events":actual["popup_events"],"open":actual["open"],"focused":actual["focused"],"caption":caption,"active":active(&snapshot)});
        for (field, expected) in phase["state"].as_object().unwrap() {
            anyhow::ensure!(
                state[field] == *expected,
                "native popup {name}/{op}/{field}: actual {}, browser {expected}",
                state[field]
            );
        }
        phases.push(json!({"op":op,"state":state}));
        if matches!(name, "single-default" | "close-Tab" | "close-Enter") {
            ui.screenshot_full()
                .await?
                .save(format!("artifacts/native-select-popup-{name}-{index}.png"))?;
        }
    }
    std::fs::write(
        format!("artifacts/native-select-popup-{name}.json"),
        serde_json::to_string_pretty(&json!({
            "name":name,"phases":phases,"all_assertions_completed":true,
            "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../../tests/fixtures/native-select-popup-browser.json"))),
            "full_component_parity":false
        }))?,
    )?;
    Ok(())
}
