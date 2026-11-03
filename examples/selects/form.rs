//! Real native projected entries and required validity versus official HTML hidden inputs.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use std::time::Duration;
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-form")
        .step("official form entry projection", move |ui| run(ui, style))
}
async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_FORM")?;
    let source: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-forms-browser.json"
    ))?;
    let spec = source
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["style"] == style && s["name"] == name)
        .context("missing source form case")?;
    ui.resize_logical(760, 360).await?;
    ui.move_mouse((740., 340.)).await?;
    let mut phases = Vec::new();
    for phase in spec["phases"].as_array().unwrap().iter().take(2) {
        let op = phase["op"].as_str().unwrap();
        if op == "change" {
            ui.invoke_command("form.change").await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("form.read").await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let native = ui.semantics_snapshot().await?;
        let root = native
            .unique_node_by_automation_id("form-case")
            .context("missing native form control")?;
        let Some(AutomationValue::Text(data)) = &root.value else {
            anyhow::bail!("missing form projection")
        };
        let data: Value = serde_json::from_str(data)?;
        assert_eq!(
            data, phase["state"]["snapshot"],
            "{style} {name} {op}: submitted entries and validity"
        );
        let trigger = native
            .unique_node_by_automation_id("form-trigger")
            .context("missing native Trigger")?;
        let expected = if phase["state"]["placeholder"] == true {
            json!("")
        } else {
            phase["state"]["display"].clone()
        };
        assert_eq!(
            trigger.value,
            Some(AutomationValue::Text(expected.as_str().unwrap().to_owned())),
            "{style} {name} {op}: actual semantic value"
        );
        phases.push(json!({"op":op,"snapshot":data}));
    }
    std::fs::write(
        format!("artifacts/native-select-form-{style}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"name":name,"phases":phases,"all_assertions_completed":true}),
        )?,
    )?;
    Ok(())
}
