//! Exercise the actual form host through platform keys and commands; compare source results.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use std::time::Duration;
pub fn scenario() -> AutomationScenario {
    AutomationScenario::new("native-mixed-form").step("official mixed form actions", run)
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let variant = std::env::var("SHADCN_FORM").unwrap_or_else(|_| "basic".into());
    let source: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/forms-browser.json"))?;
    let expected = source
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["style"] == style && case["variant"] == variant)
        .context("missing official form case")?;
    ui.wait_for_id("mixed-note").visible().await?;
    ui.move_mouse((740., 620.)).await?;
    let mut phases = Vec::new();
    for (index, phase) in expected["phases"].as_array().unwrap().iter().enumerate() {
        let op = phase["op"].as_str().unwrap();
        match op {
            "initial" => {}
            "note" => {
                let note = ui.find_by_id("mixed-note").await?;
                note.focus().await?;
                note.set_value("edited").await?;
            }
            "enter" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            _ => ui.invoke_command(format!("mixed.{op}")).await?,
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("mixed.read").await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let native = ui.semantics_snapshot().await?;
        let root = native
            .unique_node_by_automation_id("mixed-state")
            .context("missing native form readout")?;
        let Some(AutomationValue::Text(data)) = &root.value else {
            anyhow::bail!("missing native form state")
        };
        let mut data: Value = serde_json::from_str(data)?;
        let focused = native
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.clone());
        data["focus"] = json!(focused);
        let bounds = serde_json::Map::from_iter(
            [
                "mixed-note",
                "mixed-fruit",
                "mixed-cash",
                "mixed-margin",
                "mixed-submit",
                "mixed-reset",
            ]
            .into_iter()
            .map(|id| {
                let r = native
                    .unique_node_by_automation_id(id)
                    .expect("mounted form control")
                    .bounds;
                (
                    id.to_owned(),
                    json!({"x":r.x,"y":r.y,"width":r.width,"height":r.height}),
                )
            }),
        );
        data["bounds"] = Value::Object(bounds);
        let wanted = &phase["state"];
        for id in [
            "mixed-note",
            "mixed-fruit",
            "mixed-cash",
            "mixed-margin",
            "mixed-submit",
            "mixed-reset",
        ] {
            for key in ["x", "y", "width", "height"] {
                let delta = (data["bounds"][id][key].as_f64().unwrap()
                    - wanted["bounds"][id][key].as_f64().unwrap())
                .abs();
                assert!(delta <= 0.01, "{style} {variant} {index} {op}: {id} {key}");
            }
        }
        let checked: Vec<_> = ["cash", "margin"]
            .into_iter()
            .map(|value| {
                let id = format!("mixed-{value}");
                let node = native
                    .unique_node_by_automation_id(&id)
                    .expect("mounted radio");
                json!({"value":value,"checked":node.checked.expect("radio checked state")})
            })
            .collect();
        for (actual, expected) in checked.iter().zip(wanted["checked"].as_array().unwrap()) {
            assert_eq!(actual["value"], expected["value"]);
            assert_eq!(
                actual["checked"], expected["checked"],
                "{style} {variant} {index}: checked radio"
            );
        }
        data["checked"] = json!(checked);
        for key in ["entries", "valid", "focus"] {
            assert_eq!(
                data[key], wanted[key],
                "{style} {variant} {index} {op}: {key}"
            );
        }
        for key in ["fruit", "account", "events"] {
            assert_eq!(
                data["meta"][key], wanted["meta"][key],
                "{style} {variant} {index} {op}: {key}"
            );
        }
        if index == 0 || index == 7 {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-forms-{style}-{variant}-{index}.png"
            ))?;
        }
        phases.push(json!({"op":op,"state":data}));
    }
    std::fs::write(
        format!("artifacts/native-forms-{style}-{variant}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"variant":variant,"phases":phases,"all_assertions_completed":true}),
        )?,
    )?;
    Ok(())
}
