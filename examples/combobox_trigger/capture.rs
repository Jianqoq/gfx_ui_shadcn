use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, NamedKey},
    semantics::{AutomationBounds, AutomationValue, SemanticPopup, SemanticRole},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn bounds(b: AutomationBounds) -> serde_json::Value {
    serde_json::json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn read(ui: &UiAutomation) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.invoke_command("trigger.read").await?;
    let s = ui.semantics_snapshot().await?;
    let root = s
        .unique_node_by_automation_id("case")
        .ok_or_else(|| anyhow::anyhow!("Missing fixture"))?;
    let Some(AutomationValue::Text(value)) = &root.value else {
        anyhow::bail!("Missing readout")
    };
    let mut result: serde_json::Value = serde_json::from_str(value)?;
    result["focused"] = serde_json::json!(
        s.nodes
            .iter()
            .find(|n| n.focused)
            .and_then(|n| n.automation_id.as_deref())
    );
    for (key, id) in [
        ("trigger", "trigger"),
        ("input", "input"),
        ("popup", "content"),
    ] {
        result[key]=s.nodes.iter().find(|n|n.visible&&n.automation_id.as_deref()==Some(id)).map_or(serde_json::Value::Null,|n|serde_json::json!({"box":bounds(n.bounds),"role":match n.role{SemanticRole::ComboBox|SemanticRole::EditableComboBox=>Some("combobox"),SemanticRole::Dialog=>Some("dialog"),SemanticRole::Generic if key=="popup"=>Some("presentation"),_=>None},"disabled":n.disabled,"expanded":n.expanded.map(|v|v.to_string()),"hasPopup":n.has_popup.map(|v|match v{SemanticPopup::Dialog=>"dialog",_=>"listbox"}),"controlTargets":n.controls.iter().filter_map(|id|s.nodes.iter().find(|n|n.id==*id)).map(|n|serde_json::json!({"name":n.automation_id,"role":match n.role{SemanticRole::Dialog=>"dialog",SemanticRole::ListBox=>"listbox",_=>"other"}})).collect::<Vec<_>>() }));
    }
    let active = s
        .unique_node_by_automation_id("input")
        .and_then(|n| n.active_descendant);
    result["options"]=serde_json::json!(s.nodes.iter().filter(|n|n.visible&&n.automation_id.as_deref().is_some_and(|id|id.starts_with("item-"))).map(|n|serde_json::json!({"name":n.automation_id,"box":bounds(n.bounds),"selected":n.selected.map(|v|v.to_string()),"disabled":n.disabled,"highlighted":active==Some(n.id)})).collect::<Vec<_>>());
    Ok(result)
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<serde_json::Value>,
    name: &str,
) -> anyhow::Result<()> {
    let state = read(ui).await?;
    let (style, mode) = super::choice();
    let kind = super::kind();
    let frame = format!("artifacts/native-combobox-trigger-{style}-{mode}-{kind}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    let digest = format!("{:x}", Sha256::digest(std::fs::read(&frame)?));
    phases.push(serde_json::json!({"op":name,"state":state,"frame":frame,"frame_sha256":digest}));
    Ok(())
}
async fn command(ui: &UiAutomation, name: &str) -> anyhow::Result<()> {
    ui.invoke_command(format!("trigger.{name}")).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    Ok(())
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("trigger").visible().await?;
    let mut phases = Vec::new();
    record(&ui, &mut phases, "initial").await?;
    command(&ui, "focus").await?;
    record(&ui, &mut phases, "focus-trigger").await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    record(&ui, &mut phases, "keyboard-open").await?;
    ui.find_by_id("input")
        .await?
        .set_value(AutomationValue::Text("bl".into()))
        .await?;
    record(&ui, &mut phases, "filter").await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    record(&ui, &mut phases, "highlight-filtered").await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    record(&ui, &mut phases, "select-blueberry").await?;
    command(&ui, "focus").await?;
    ui.press_key(Key::Named(NamedKey::ArrowUp)).await?;
    record(&ui, &mut phases, "keyboard-reopen").await?;
    ui.find_by_id("input")
        .await?
        .set_value(AutomationValue::Text("Blueberry".into()))
        .await?;
    record(&ui, &mut phases, "search-selected").await?;
    ui.find_by_id("input")
        .await?
        .set_value(AutomationValue::Text(" \u{feff}Blueberry \u{feff}".into()))
        .await?;
    record(&ui, &mut phases, "search-trimmed").await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    record(&ui, &mut phases, "escape").await?;
    command(&ui, "reset").await?;
    ui.find_by_id("trigger").await?.click().await?;
    record(&ui, &mut phases, "pointer-open").await?;
    if super::kind() == "popup" {
        ui.find_by_id("trigger").await?.click().await?;
        record(&ui, &mut phases, "pointer-close").await?;
        ui.find_by_id("trigger").await?.click().await?;
        record(&ui, &mut phases, "pointer-reopen").await?;
    }
    command(&ui, "resize").await?;
    record(&ui, &mut phases, "resize-open").await?;
    ui.find_by_id("outside").await?.click().await?;
    record(&ui, &mut phases, "outside").await?;
    command(&ui, "reset").await?;
    command(&ui, "own-disabled").await?;
    record(&ui, &mut phases, "own-disabled").await?;
    command(&ui, "reset").await?;
    command(&ui, "readonly").await?;
    ui.find_by_id("trigger").await?.click().await?;
    record(&ui, &mut phases, "readonly-click").await?;
    command(&ui, "reset").await?;
    command(&ui, "disabled").await?;
    record(&ui, &mut phases, "disabled").await?;
    if super::kind() == "embedded" {
        ui.find_by_id("input").await?.focus().await?;
        ui.type_text("Ap").await?;
        record(&ui, &mut phases, "disabled-type").await?;
        command(&ui, "reset").await?;
        ui.find_by_id("input")
            .await?
            .set_value(AutomationValue::Text("bl".into()))
            .await?;
        ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
        ui.press_key(Key::Named(NamedKey::Enter)).await?;
        // Selection is a precondition of the disabled-clear check. Its native option
        // may materialize on a frame after the keyboard event is received.
        ui.wait_for_id("input").value("Blueberry").await?;
        command(&ui, "disabled").await?;
        ui.find_by_id("input")
            .await?
            .set_value(AutomationValue::Text(String::new()))
            .await?;
        record(&ui, &mut phases, "disabled-clear").await?;
    }
    command(&ui, "reset").await?;
    command(&ui, "focus").await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    record(&ui, &mut phases, "tab-open").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    record(&ui, &mut phases, "tab-out").await?;
    command(&ui, "reset").await?;
    command(&ui, "focus").await?;
    ui.press_key(Key::Character("b".into())).await?;
    record(&ui, &mut phases, "typeahead-disabled-label").await?;
    ui.press_key(Key::Character("b".into())).await?;
    record(&ui, &mut phases, "typeahead-cycle").await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    command(&ui, "focus").await?;
    ui.press_key(Key::Character("a".into())).await?;
    record(&ui, &mut phases, "typeahead-after-reopen").await?;
    let (style, mode) = super::choice();
    let kind = super::kind();
    std::fs::write(
        format!("artifacts/native-combobox-trigger-{style}-{mode}-{kind}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"kind":kind,"phases":phases,"reduced_motion":true,"full_component_parity":false,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/combobox-trigger-browser.json")?))}),
        )?,
    )?;
    Ok(())
}
