//! Replay real application mutations, navigation and scroll arrows against the pinned browser.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    lib::tokio::time::sleep,
    semantics::{AutomationSnapshot, SemanticRole},
};
use serde_json::{Value, json};
use std::time::Duration;
fn reading(snapshot: &AutomationSnapshot, include_rows: bool) -> anyhow::Result<Value> {
    let popup = snapshot
        .unique_node_by_automation_id("light-scroll-content")
        .context("missing popup")?
        .bounds;
    let group = snapshot
        .unique_node_by_automation_id("light-scroll-group")
        .context("missing group")?
        .bounds;
    let rows = include_rows.then(|| snapshot.nodes.iter()
        .filter(|node| node.role == SemanticRole::ListBoxOption)
        .map(|node| json!({"id":node.automation_id,"top":node.bounds.y-group.y,"height":node.bounds.height}))
        .collect::<Vec<_>>());
    Ok(
        json!({"x":popup.x,"popupY":popup.y,"width":popup.width,"height":popup.height,
        "groupHeight":group.height,"scroll":popup.y-group.y,"rows":rows,
        "focused":snapshot.nodes.iter().find(|node|node.focused).and_then(|node|node.automation_id.clone())}),
    )
}
fn compare(actual: &Value, expected: &Value, label: &str) {
    assert!(
        super::scroll::matches(actual, expected),
        "{label}: native geometry {:?}, source {:?}",
        ["x", "popupY", "width", "height", "groupHeight", "scroll"].map(|key| (key, &actual[key])),
        ["x", "popupY", "width", "height", "groupHeight", "scroll"]
            .map(|key| (key, &expected[key]))
    );
    assert_eq!(
        actual["focused"], expected["focused"],
        "actual focus owner differs"
    );
    if let Some(rows) = expected["rows"].as_array() {
        let native = actual["rows"].as_array().unwrap();
        assert_eq!(native.len(), rows.len());
        for (a, b) in native.iter().zip(rows) {
            assert_eq!(a["id"], b["id"]);
            for axis in ["top", "height"] {
                assert!(
                    (a[axis].as_f64().unwrap() - b[axis].as_f64().unwrap()).abs() < 0.05,
                    "row {axis}: {a}, source {b}"
                );
            }
        }
    }
}
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-dynamic")
        .step("mutate the retained native list", move |ui| run(ui, style))
}
async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let aligned = std::env::var("SHADCN_SELECT_ALIGN").as_deref() != Ok("false");
    let oracle: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-dynamic-browser.json"
    ))?;
    let spec = oracle
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["style"] == style && row["aligned"] == aligned)
        .unwrap();
    ui.resize_logical(1040, 360).await?;
    ui.move_mouse((1000., 350.)).await?;
    ui.find_by_id("light-scroll-trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("light-scroll-content").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let mut phases = Vec::new();
    for phase in spec["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        if op != "initial" {
            ui.invoke_command(format!("light-scroll.dynamic.{op}"))
                .await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
        }
        let changed = reading(&ui.semantics_snapshot().await?, true)?;
        compare(&changed, &phase["changed"], op);
        let mut navigation = Vec::new();
        for (index, key) in [
            Key::Named(NamedKey::End),
            Key::Character("z".into()),
            Key::Named(NamedKey::Home),
        ]
        .into_iter()
        .enumerate()
        {
            if index == 1 {
                sleep(Duration::from_millis(800)).await;
            }
            ui.press_key(key).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let result = reading(&ui.semantics_snapshot().await?, false)?;
            compare(
                &result,
                &phase["navigation"][index],
                &format!("{op} navigation {index}"),
            );
            navigation.push(result);
        }
        let steps = if !phase["steps"].as_array().unwrap().is_empty() {
            let home = navigation.last().unwrap();
            super::scroll::hover_to(&ui, home, &phase["steps"], false).await?
        } else {
            Value::Null
        };
        phases.push(
            json!({"op":op,"changed":changed,"navigation":navigation,"last_arrow_step":steps}),
        );
    }
    let stem = format!("artifacts/native-select-dynamic-{style}-{aligned}");
    std::fs::write(
        format!("{stem}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"aligned":aligned,"phases":phases,"all_assertions_completed":true
        }))?,
    )?;
    ui.screenshot_full().await?.save(format!("{stem}.png"))?;
    Ok(())
}
