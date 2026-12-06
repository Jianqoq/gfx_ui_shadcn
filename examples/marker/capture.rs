use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn idle(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(())
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    idle(ui).await?;
    ui.invoke_command("marker.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("marker-case")
        .ok_or_else(|| anyhow::anyhow!("Missing native Marker readout"))?;
    let Some(AutomationValue::Text(text)) = &node.value else {
        anyhow::bail!("Missing native Marker state")
    };
    Ok(serde_json::from_str(text)?)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    ui.wait_for_id("button").visible().await?;
    let mut phases = Vec::new();
    let live = ui.find_by_id("live").await?.snapshot().await?.id;
    for (variant, direction) in [
        ("separator", "ltr"),
        ("border", "rtl"),
        ("default", "rtl"),
        ("separator", "rtl"),
        ("separator", "ltr"),
    ] {
        ui.invoke_command(format!("marker.{direction}")).await?;
        ui.invoke_command(format!("marker.{variant}")).await?;
        let snapshot = read(&ui).await?;
        anyhow::ensure!(
            ui.find_by_id("live").await?.snapshot().await?.id == live,
            "Direction or variant changes replaced the Marker root"
        );
        phases.push(json!({"variant":variant,"direction":direction,"snapshot":snapshot}));
    }
    let mut anchor_frames = serde_json::Map::new();
    for id in ["anchor-root", "anchor-placeholder", "semantic-link"] {
        let node = ui.find_by_id(id).await?.snapshot().await?;
        let b = node.bounds;
        ui.move_mouse((b.x + b.width - 8., b.y + b.height / 2.))
            .await?;
        idle(&ui).await?;
        let frame = format!("artifacts/native-marker-{style}-{mode}-{id}-hover.png");
        ui.screenshot_logical((b.x as u32, b.y as u32, b.width as u32, b.height as u32))
            .await?
            .save(&frame)?;
        anchor_frames.insert(id.to_owned(), json!(frame));
    }
    ui.move_mouse((880., 1120.)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let exposed_images = snapshot
        .nodes
        .iter()
        .filter(|n| {
            n.role == SemanticRole::Image && n.name.as_deref() == Some("Decorative marker icon")
        })
        .count();
    let button = snapshot
        .unique_node_by_automation_id("button")
        .ok_or_else(|| anyhow::anyhow!("Missing custom Marker button"))?;
    anyhow::ensure!(
        button.role == SemanticRole::Button && button.focusable && button.invokable,
        "Custom Marker root lost caller semantics"
    );
    ui.find_by_name("the details").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("button").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let b = button.bounds;
    ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
        .await?;
    let mut tab_links = Vec::new();
    for (role, name) in [
        (SemanticRole::Link, "Open summary"),
        (SemanticRole::Button, "Info"),
        (SemanticRole::Link, "release notes"),
    ] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_name(name).focused(true).await?;
        let node = ui.find_by_name(name).await?.snapshot().await?;
        anyhow::ensure!(node.role == role && node.invokable);
        if role == SemanticRole::Button {
            ui.press_key(Key::Named(NamedKey::Space)).await?;
        }
        tab_links.push(name);
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("anchor-root").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("semantic-link").focused(true).await?;
    ui.click((880., 1080.), MouseButton::Left).await?;
    ui.wait_for_name("release notes").focused(false).await?;
    ui.wait_for_id("button").focused(false).await?;
    let activation = read(&ui).await?["state"].clone();
    anyhow::ensure!(
        activation["presses"] == 2
            && activation["linkPresses"] == 1
            && activation["inlinePresses"] == 1
            && exposed_images == 0,
        "Marker activation or decoration semantics differ"
    );
    let frame = format!("artifacts/native-marker-{style}-{mode}-default.png");
    ui.screenshot_full().await?.save(&frame)?;
    let reference = std::fs::read("tests/fixtures/marker-browser.json")?;
    std::fs::write(
        format!("artifacts/native-marker-{style}-{mode}-default.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"name":"default","phases":phases,
            "activation":activation,"anchors":anchor_frames,"tabLinks":tab_links,"exposedImages":exposed_images,"frame":frame,
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(reference))
        }))?,
    )?;
    Ok(())
}
