//! Whole native removal sequences: real selection, app mutations, values, callbacks and keyboard slots.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use std::time::Duration;
fn normalize(mut events: Value) -> Value {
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
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("removal.read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("removal-case")
        .context("missing case")?;
    let Some(AutomationValue::Text(meta)) = &node.value else {
        anyhow::bail!("missing native state")
    };
    let meta: Value = serde_json::from_str(meta)?;
    let popup = if meta["open"] == true {
        snapshot.unique_node_by_automation_id("removal-popup").map(|n|json!({"x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height}))
    } else {
        None
    };
    let options:Vec<_>=snapshot.nodes.iter().filter(|n|n.role==SemanticRole::ListBoxOption).map(|n|{
        let id=n.automation_id.as_deref().unwrap();json!({"id":id,"selected":n.selected.unwrap_or(false),"disabled":n.disabled,"tabIndex":meta["tabs"][id]})
    }).collect();
    let display = snapshot
        .unique_node_by_automation_id("removal-trigger")
        .context("missing trigger")?
        .value
        .as_ref();
    let Some(AutomationValue::Text(display)) = display else {
        anyhow::bail!("missing display")
    };
    let focused = snapshot.nodes.iter().find(|n| n.focused).and_then(|n| {
        n.automation_id
            .clone()
            .or_else(|| (n.role == SemanticRole::ListBox).then(|| "listbox".into()))
    });
    Ok(
        json!({"value":meta["value"],"open":meta["open"],"events":normalize(meta["events"].clone()),"popup":popup,"options":options,"semanticValue":display,"focused":focused}),
    )
}
fn compare(actual: &Value, expected: &Value, phase: &str) {
    for key in ["value", "open", "focused", "options"] {
        assert_eq!(actual[key], expected[key], "{phase}: {key}");
    }
    // Native ComboBox's AX value is empty when HTML Value paints its placeholder.
    // Final raster comparisons check that visible placeholder independently.
    let empty =
        expected["value"].is_null() || expected["value"].as_array().is_some_and(Vec::is_empty);
    assert_eq!(
        actual["semanticValue"],
        if empty {
            json!("")
        } else {
            expected["display"].clone()
        },
        "{phase}: semantic value"
    );
    assert_eq!(
        actual["events"],
        normalize(expected["events"].clone()),
        "{phase}: events"
    );
    if expected["popup"].is_null() {
        assert!(actual["popup"].is_null());
    } else {
        for axis in ["x", "y", "width", "height"] {
            assert!(
                (actual["popup"][axis].as_f64().unwrap()
                    - expected["popup"][axis].as_f64().unwrap())
                .abs()
                    < 0.05,
                "{phase}: popup {axis}: {} vs {}",
                actual["popup"],
                expected["popup"]
            );
        }
    }
}
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-removal")
        .step("official deletion and empty-list behavior", move |ui| {
            run(ui, style)
        })
}
async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_REMOVAL")?;
    let aligned = std::env::var("SHADCN_SELECT_ALIGN").as_deref() != Ok("false");
    let oracle: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-removals-browser.json"
    ))?;
    let spec = oracle
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name && s["style"] == style && s["aligned"] == aligned)
        .unwrap();
    let cases: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-removal-cases.json"
    ))?;
    let case = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .unwrap();
    ui.resize_logical(1040, 360).await?;
    ui.move_mouse((1000., 350.)).await?;
    ui.find_by_id("removal-trigger").await?.focus().await?;
    let mut phases = Vec::new();
    for phase in spec["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        match op {
            "initial" => {}
            "chosen" => {
                if case["empty"] == true {
                    ui.invoke_command("removal.open").await?;
                } else {
                    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    ui.press_key(Key::Character(
                        if case["multiple"] == true { "g" } else { "b" }.into(),
                    ))
                    .await?;
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                }
            }
            "focus-first" => ui.press_key(Key::Named(NamedKey::ArrowUp)).await?,
            "condition" => {
                if let Some(condition) = case["condition"].as_str() {
                    ui.invoke_command(format!("removal.{condition}")).await?;
                }
            }
            _ => ui.invoke_command(format!("removal.{op}")).await?,
        }
        let state = read(&ui).await?;
        compare(&state, &phase["state"], op);
        phases.push(json!({"op":op,"state":state}));
    }
    let stem = format!("artifacts/native-select-removal-{style}-{aligned}-{name}");
    std::fs::write(
        format!("{stem}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"aligned":aligned,"name":name,"phases":phases,"all_assertions_completed":true}),
        )?,
    )?;
    ui.screenshot_full().await?.save(format!("{stem}.png"))?;
    Ok(())
}
