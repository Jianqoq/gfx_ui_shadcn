//! Source/native acceptance reads resolved semantics after real platform interaction and layout.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    semantics::{
        AutomationNodeId, AutomationSnapshot, AutomationValue, SemanticPopup, SemanticRole,
    },
};
use serde_json::{Value, json};
use std::time::Duration;
fn targets(snapshot: &AutomationSnapshot, ids: &[AutomationNodeId]) -> Vec<String> {
    ids.iter()
        .map(|id| {
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.id == *id)
                .expect("semantic relation target must be present");
            node.automation_id.clone().unwrap_or_else(|| {
                if node.role == SemanticRole::ListBox {
                    "listbox".into()
                } else {
                    panic!("unnamed semantic relation target")
                }
            })
        })
        .collect()
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("ax.read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let root = snapshot
        .unique_node_by_automation_id("ax-case")
        .context("missing accessibility case")?;
    let Some(AutomationValue::Text(meta)) = &root.value else {
        anyhow::bail!("missing native accessibility state")
    };
    let meta: Value = serde_json::from_str(meta)?;
    let trigger = snapshot
        .unique_node_by_automation_id("ax-trigger")
        .context("missing trigger")?;
    assert_eq!(trigger.has_popup, Some(SemanticPopup::ListBox));
    assert_eq!(
        trigger.expandable,
        !trigger.disabled && trigger.read_only != Some(true),
        "the platform expansion action must follow actual input availability"
    );
    let list = if meta["open"] == true {
        let list = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::ListBox)
            .context("missing listbox")?;
        let group = snapshot
            .unique_node_by_automation_id("ax-group")
            .context("missing group")?;
        let label_id = group.labelled_by.first().context("missing group label")?;
        let label = snapshot
            .nodes
            .iter()
            .find(|n| n.id == *label_id)
            .context("missing labelled-by target")?;
        let options:Vec<_>=snapshot.nodes.iter().filter(|n|n.role==SemanticRole::ListBoxOption).map(|n|json!({"id":n.automation_id,"selected":n.selected.unwrap_or(false),"disabled":n.disabled})).collect();
        Some(
            json!({"multiple":list.multiselectable.unwrap_or(false),"groupName":label.name,"options":options}),
        )
    } else {
        None
    };
    Ok(json!({"open":meta["open"],"value":meta["value"],"trigger":{
        "hasPopup":"listbox","expanded":trigger.expanded.unwrap_or(false),"disabled":trigger.disabled,
        "readOnly":trigger.read_only.unwrap_or(false),"required":trigger.required.unwrap_or(false),"invalid":trigger.invalid.unwrap_or(false),
        "controls":targets(&snapshot,&trigger.controls),"labels":targets(&snapshot,&trigger.labelled_by),
        "descriptions":targets(&snapshot,&trigger.described_by),"errors":targets(&snapshot,trigger.error_message.as_slice()),
    },"list":list}))
}
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-accessibility")
        .step("official accessible state and relations", move |ui| {
            run(ui, style)
        })
}
async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_ACCESSIBILITY")?;
    let oracle: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-accessibility-browser.json"
    ))?;
    let spec = oracle
        .as_array()
        .unwrap()
        .iter()
        .find(|spec| spec["style"] == style && spec["name"] == name)
        .unwrap();
    ui.resize_logical(1040, 480).await?;
    ui.move_mouse((1000., 470.)).await?;
    let mut phases = Vec::new();
    let mut captured_open = false;
    for phase in spec["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        match op {
            "initial" => {}
            "escape" => ui.press_key(Key::Named(NamedKey::Escape)).await?,
            _ => ui.invoke_command(format!("ax.{op}")).await?,
        }
        let actual = read(&ui).await?;
        assert_eq!(actual, phase["state"], "{style} {name} {op}");
        phases.push(json!({"op":op,"state":actual}));
        if op == "open" && !captured_open {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-select-accessibility-{style}-{name}-open.png"
            ))?;
            captured_open = true;
        }
    }
    let stem = format!("artifacts/native-select-accessibility-{style}-{name}");
    std::fs::write(
        format!("{stem}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"name":name,"phases":phases,"all_assertions_completed":true}),
        )?,
    )?;
    ui.screenshot_full().await?.save(format!("{stem}.png"))?;
    Ok(())
}
