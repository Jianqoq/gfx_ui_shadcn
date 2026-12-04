use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.invoke_command("combobox.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("combobox-case")
        .ok_or_else(|| anyhow::anyhow!("Missing Combobox fixture"))?;
    let Some(AutomationValue::Text(value)) = &node.value else {
        anyhow::bail!("Missing readout")
    };
    let mut value: serde_json::Value = serde_json::from_str(value)?;
    value["nodes"]=serde_json::json!(snapshot.nodes.iter().map(|n|serde_json::json!({"id":n.automation_id,"role":format!("{:?}",n.role),"focusable":n.focusable,"focused":n.focused,"disabled":n.disabled,"selected":n.selected,"expanded":n.expanded,"visible":n.visible,"box":{"x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height}})).collect::<Vec<_>>());
    let input = snapshot.unique_node_by_automation_id("input");
    value["semanticActive"] = serde_json::json!(
        input
            .and_then(|n| n.active_descendant)
            .and_then(|id| snapshot.nodes.iter().find(|n| n.id == id))
            .and_then(|n| n.automation_id.clone())
    );
    value["focused"] = serde_json::json!(
        snapshot
            .nodes
            .iter()
            .find(|n| n.focused)
            .and_then(|n| n.automation_id.clone())
    );
    Ok(value)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("input").visible().await?;
    if super::kind() == "grid" {
        return grid(&ui).await;
    }
    let mut phases = Vec::new();
    phases.push(serde_json::json!({"op":"initial","state":read(&ui).await?}));
    ui.click((70., 40.), MouseButton::Left).await?;
    phases.push(serde_json::json!({"op":"click","state":read(&ui).await?}));
    for key in [
        NamedKey::ArrowDown,
        NamedKey::ArrowDown,
        NamedKey::ArrowUp,
        NamedKey::Home,
        NamedKey::Escape,
    ] {
        ui.press_key(Key::Named(key)).await?;
        phases.push(serde_json::json!({"op":format!("{key:?}"),"state":read(&ui).await?}));
    }
    ui.find_by_id("input")
        .await?
        .set_value(AutomationValue::Text("bl".into()))
        .await?;
    phases.push(serde_json::json!({"op":"filter-bl","state":read(&ui).await?}));
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    phases.push(serde_json::json!({"op":"filtered-down","state":read(&ui).await?}));
    let (style, mode) = super::choice();
    let name = super::kind();
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-combobox-{style}-{mode}-{name}-filtered.png"
    ))?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    phases.push(serde_json::json!({"op":"select-blueberry","state":read(&ui).await?}));
    anyhow::ensure!(
        phases.last().unwrap()["state"]["value"] == "Blueberry",
        "Native selection failed"
    );
    ui.find_by_id("clear").await?.click().await?;
    phases.push(serde_json::json!({"op":"clear","state":read(&ui).await?}));
    ui.find_by_id("input")
        .await?
        .set_value(AutomationValue::Text("zzz".into()))
        .await?;
    phases.push(serde_json::json!({"op":"empty","state":read(&ui).await?}));
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    phases.push(serde_json::json!({"op":"submit-no-highlight","state":read(&ui).await?}));
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    phases.push(serde_json::json!({"op":"escape-empty","state":read(&ui).await?}));
    ui.find_by_id("outside").await?.click().await?;
    phases.push(serde_json::json!({"op":"outside","state":read(&ui).await?}));
    ui.find_by_id("disable").await?.click().await?;
    phases.push(serde_json::json!({"op":"disabled","state":read(&ui).await?}));
    ui.find_by_id("disable").await?.click().await?;
    ui.find_by_id("readonly").await?.click().await?;
    phases.push(serde_json::json!({"op":"readonly","state":read(&ui).await?}));
    ui.move_mouse((880., 630.)).await?;
    let frame = format!("artifacts/native-combobox-{style}-{mode}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    ui.find_by_id("readonly").await?.click().await?;
    ui.find_by_id("input").await?.click().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.find_by_id("item-Blueberry").await?.click().await?;
    let pointer = read(&ui).await?;
    anyhow::ensure!(
        pointer["focused"] == "input" && pointer["value"] == "Blueberry",
        "option pointer activation stole input focus"
    );
    std::fs::write(
        format!("artifacts/native-combobox-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"name":name,"phases":phases,"frame":frame,"pointer":pointer,"full_component_parity":false,"reduced_motion":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/combobox-browser.json")?))}),
        )?,
    )?;
    Ok(())
}

async fn grid(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.find_by_id("input").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    ui.press_key(Key::Named(NamedKey::ArrowLeft)).await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    anyhow::ensure!(
        read(ui).await?["open"] == false,
        "closed grid intercepted ArrowDown"
    );
    ui.type_text("X").await?;
    let typed = read(ui).await?;
    anyhow::ensure!(
        typed["input"] == "abX" && typed["open"] == true,
        "closed caret or typed disclosure: {typed}"
    );

    ui.press_key(Key::Named(NamedKey::ArrowLeft)).await?;
    ui.type_text("Y").await?;
    let edited = read(ui).await?;
    anyhow::ensure!(
        edited["input"] == "abYX" && edited["active"].is_null(),
        "unhighlighted grid intercepted ArrowLeft: {edited}"
    );

    for (key, value) in [
        (NamedKey::ArrowDown, "Apple"),
        (NamedKey::ArrowRight, "Banana"),
        (NamedKey::Enter, "Banana"),
        (NamedKey::ArrowDown, "Café"),
        (NamedKey::ArrowLeft, "Blueberry"),
    ] {
        ui.press_key(Key::Named(key)).await?;
        let state = read(ui).await?;
        anyhow::ensure!(
            state["open"] == true
                && state["active"] == value
                && state["focused"] == "input"
                && state["value"].is_null(),
            "unexpected grid state after {key:?}: {state}"
        );
    }
    let (style, mode) = super::choice();
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-combobox-{style}-{mode}-grid.png"))?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    let selected = read(ui).await?;
    anyhow::ensure!(
        selected["value"] == "Blueberry"
            && selected["open"] == false
            && selected["focused"] == "input",
        "grid selection failed: {selected}"
    );
    println!(
        "Combobox grid in {style}/{mode}: closed and open caret, arrows, disabled option and selection passed"
    );
    Ok(())
}
