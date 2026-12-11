//! Real press-drag-release input, checked against captured official browser outcomes.
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use std::time::Duration;
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-pointer")
        .step("official pointer selection policy", move |ui| {
            run(ui, style)
        })
}
async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_POINTER")?;
    let cancelled = std::env::var_os("SHADCN_SELECT_CANCEL").is_some();
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-pointer-browser.json"
    ))?;
    let spec = reference
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["style"] == style && s["name"] == name)
        .unwrap();
    let mut outcome = spec["result"].clone();
    if cancelled {
        outcome["open"] = true.into();
        outcome["value"] = "banana".into();
        outcome["events"].as_array_mut().unwrap().truncate(1);
    }
    let point = |v: &serde_json::Value| {
        (
            v["x"].as_f64().unwrap() as f32,
            v["y"].as_f64().unwrap() as f32,
        )
    };
    ui.wait_for_id("light-selected-trigger").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    if spec["origin"].is_string() {
        ui.find_by_id("light-selected-trigger")
            .await?
            .focus()
            .await?;
        ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.wait_for_id("light-selected-content").visible().await?;
    }
    ui.mouse_down_at(point(&spec["start"]), MouseButton::Left)
        .await?;
    // Measure the lazy popup before testing the held press against its hit geometry.
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.wait_for_id("light-selected-content").visible().await?;
    std::thread::sleep(Duration::from_millis(spec["hold"].as_u64().unwrap()));
    let mut end = point(&spec["start"]);
    for p in spec["path"].as_array().unwrap() {
        end = point(p);
        ui.move_mouse(end).await?;
    }
    std::thread::sleep(Duration::from_millis(16));
    if cancelled {
        ui.reset_input().await?;
    } else {
        ui.mouse_up_at(end, MouseButton::Left).await?;
    }
    ui.wait_for_id("light-selected-trigger")
        .expanded(outcome["open"].as_bool().unwrap())
        .await?;
    ui.wait_for_id("light-selected-trigger")
        .value(match outcome["value"].as_str().unwrap() {
            "blueberry" => "Blueberry",
            _ => "Banana",
        })
        .await?;
    let snapshot = ui.semantics_snapshot().await?;
    let Some(AutomationValue::Text(events)) = &snapshot
        .unique_node_by_automation_id("light-selected-case")
        .unwrap()
        .value
    else {
        anyhow::bail!("missing Select event history")
    };
    let mut actual: serde_json::Value = serde_json::from_str(events)?;
    let mut expected = outcome["events"].clone();
    for event in expected
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .chain(actual.as_array_mut().unwrap().iter_mut())
    {
        event["reason"] = serde_json::json!(
            event["reason"]
                .as_str()
                .unwrap()
                .replace('-', "")
                .to_lowercase()
        );
    }
    assert_eq!(actual, expected, "{style} {name} cancelled={cancelled}");
    ui.reset_input().await?;
    let suffix = if cancelled { "-cancelled" } else { "" };
    std::fs::write(
        format!("artifacts/native-select-pointer-{style}-{name}{suffix}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"name":name,"cancelled":cancelled,"events":actual,"all_assertions_completed":true}),
        )?,
    )?;
    println!("{style}/{name} matched the single-button browser case");
    Ok(())
}
