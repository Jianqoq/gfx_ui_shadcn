use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, NamedKey},
    semantics::{AutomationBounds, AutomationValue},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn bounds(b: AutomationBounds) -> serde_json::Value {
    serde_json::json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn read(ui: &UiAutomation) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.invoke_command("chips.read").await?;
    let s = ui.semantics_snapshot().await?;
    let root = s
        .unique_node_by_automation_id("case")
        .ok_or_else(|| anyhow::anyhow!("Missing fixture"))?;
    let Some(AutomationValue::Text(value)) = &root.value else {
        anyhow::bail!("Missing readout")
    };
    let mut result: serde_json::Value = serde_json::from_str(value)?;
    let input = s
        .unique_node_by_automation_id("input")
        .ok_or_else(|| anyhow::anyhow!("Missing input"))?;
    let chips = s
        .unique_node_by_automation_id("chips")
        .ok_or_else(|| anyhow::anyhow!("Missing chips"))?;
    result["focused"] = serde_json::json!(
        s.nodes
            .iter()
            .find(|n| n.focused)
            .and_then(|n| n.automation_id.as_deref())
    );
    result["chips"] = serde_json::json!({"box":bounds(chips.bounds),"role":if chips.role==gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::Toolbar{Some("toolbar")}else{None}});
    result["input"] = serde_json::json!({"box":bounds(input.bounds),"disabled":input.disabled,"readOnly":input.read_only,"value":result["query"]});
    result["values"]=serde_json::json!(s.nodes.iter().filter(|n|n.visible&&n.automation_id.as_deref().is_some_and(|id|id.starts_with("chip-"))).map(|n|{let name=n.automation_id.as_deref().unwrap();let remove_id=name.replacen("chip-","remove-",1);let remove=s.unique_node_by_automation_id(&remove_id).unwrap();serde_json::json!({"name":name,"box":bounds(n.bounds),"remove":{"box":bounds(remove.bounds)},"text":name.strip_prefix("chip-").unwrap()})}).collect::<Vec<_>>());
    Ok(result)
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<serde_json::Value>,
    name: &str,
) -> anyhow::Result<()> {
    let state = read(ui).await?;
    let (style, mode) = super::choice();
    let direction = super::direction();
    let frame = format!("artifacts/native-combobox-chips-{style}-{mode}-{direction}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    let frame_sha256 = format!("{:x}", Sha256::digest(std::fs::read(&frame)?));
    phases.push(
        serde_json::json!({"op":name,"state":state,"frame":frame,"frame_sha256":frame_sha256}),
    );
    Ok(())
}
async fn command(ui: &UiAutomation, name: &str) -> anyhow::Result<()> {
    ui.invoke_command(format!("chips.{name}")).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    Ok(())
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("input").visible().await?;
    let mut phases = Vec::new();
    let previous = if super::direction() == "rtl" {
        NamedKey::ArrowRight
    } else {
        NamedKey::ArrowLeft
    };
    let next = if super::direction() == "rtl" {
        NamedKey::ArrowLeft
    } else {
        NamedKey::ArrowRight
    };
    record(&ui, &mut phases, "initial").await?;
    command(&ui, "focus").await?;
    record(&ui, &mut phases, "focus-input").await?;
    for (key, name) in [
        (previous, "previous-last"),
        (previous, "previous-first"),
        (next, "next-last"),
        (NamedKey::Delete, "delete-last-chip"),
        (NamedKey::Enter, "return-to-input"),
        (NamedKey::Backspace, "empty-backspace"),
    ] {
        ui.press_key(Key::Named(key)).await?;
        record(&ui, &mut phases, name).await?;
    }
    command(&ui, "reset").await?;
    command(&ui, "focus").await?;
    ui.press_key(Key::Named(previous)).await?;
    ui.type_text("q").await?;
    record(&ui, &mut phases, "character-handoff").await?;
    command(&ui, "reset").await?;
    ui.find_by_id("remove-Apple").await?.click().await?;
    record(&ui, &mut phases, "pointer-remove-first").await?;
    command(&ui, "reset").await?;
    command(&ui, "veto").await?;
    ui.find_by_id("remove-Apple").await?.click().await?;
    record(&ui, &mut phases, "cancelled-remove").await?;
    command(&ui, "reset").await?;
    command(&ui, "readonly").await?;
    command(&ui, "focus").await?;
    ui.press_key(Key::Named(NamedKey::Backspace)).await?;
    record(&ui, &mut phases, "readonly-backspace").await?;
    command(&ui, "reset").await?;
    command(&ui, "disabled").await?;
    record(&ui, &mut phases, "disabled").await?;
    command(&ui, "reset").await?;
    command(&ui, "narrow").await?;
    record(&ui, &mut phases, "narrow-wrap").await?;
    let (style, mode) = super::choice();
    let direction = super::direction();
    std::fs::write(
        format!("artifacts/native-combobox-chips-{style}-{mode}-{direction}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"direction":direction,"phases":phases,"reduced_motion":true,"full_component_parity":false,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/combobox-chips-browser.json")?))}),
        )?,
    )?;
    Ok(())
}
