//! Pointer actions use actual retained bounds; snapshots are never filled from source expectations.
use super::*;
use gfx_ui::{
    automation::{AutomationSelector, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationBounds, AutomationValue, SemanticRole},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::Duration;
fn bounds(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn point(ui: &UiAutomation, at: &Value) -> anyhow::Result<(f32, f32)> {
    let snapshot = ui.semantics_snapshot().await?;
    let part = at["part"].as_str().unwrap();
    let b = if let Some(ordinal) = part.strip_prefix("thumb:") {
        snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .nth(ordinal.parse()?)
            .ok_or_else(|| anyhow::anyhow!("Missing native thumb {ordinal}"))?
            .bounds
    } else {
        snapshot
            .unique_node_by_automation_id("control")
            .unwrap()
            .bounds
    };
    Ok((
        b.x + b.width * at["fraction"][0].as_f64().unwrap() as f32
            + at["offset"][0].as_f64().unwrap_or(0.) as f32,
        b.y + b.height * at["fraction"][1].as_f64().unwrap() as f32
            + at["offset"][1].as_f64().unwrap_or(0.) as f32,
    ))
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot.unique_node_by_automation_id("status").unwrap();
    let Some(AutomationValue::Text(text)) = &node.value else {
        anyhow::bail!("Missing native state")
    };
    let mut state: Value = serde_json::from_str(text)?;
    for (id, key) in [
        ("slider", "root"),
        ("control", "control"),
        ("track", "track"),
        ("range", "range"),
    ] {
        state[key] = bounds(
            snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?
                .bounds,
        );
    }
    state["thumbs"] = Value::Array(
        snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| {
                json!({
                 "id":format!("{:?}",n.id),"box":bounds(n.bounds),
                 "now":match n.value{Some(AutomationValue::Number(value))=>Some(value),_=>None},
                 "text":n.value_text,"focused":n.focused,"disabled":!n.value_settable,
                })
            })
            .collect(),
    );
    Ok(state)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/slider-alignment-cases.json"
    ))?;
    let case = cases.iter().find(|c| c["name"] == name).unwrap();
    ui.wait_for_id("scene").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let initial = ui.semantics_snapshot().await?;
    if initial
        .nodes
        .iter()
        .any(|n| n.role == SemanticRole::Slider && n.focusable)
    {
        ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(0))
            .await?
            .focus()
            .await?;
    }
    let mut phases = Vec::new();
    for (index, op) in std::iter::once(json!({"label":"initial"}))
        .chain(case["changes"].as_array().unwrap().iter().cloned())
        .enumerate()
    {
        if op.get("patch").is_some() {
            ui.invoke_command(format!("slider-alignment.patch.{}", index - 1))
                .await?;
        } else {
            match op["action"].as_str() {
                Some("down") => {
                    ui.move_mouse(point(&ui, &op["at"]).await?).await?;
                    ui.mouse_down(MouseButton::Left).await?;
                }
                Some("move") => {
                    ui.move_mouse(point(&ui, &op["at"]).await?).await?;
                }
                Some("up") => {
                    ui.mouse_up(MouseButton::Left).await?;
                }
                Some("key") => {
                    ui.press_key(Key::Named(match op["key"].as_str().unwrap() {
                        "ArrowRight" => NamedKey::ArrowRight,
                        "PageUp" => NamedKey::PageUp,
                        "End" => NamedKey::End,
                        "Home" => NamedKey::Home,
                        _ => anyhow::bail!("Unknown alignment key"),
                    }))
                    .await?;
                }
                None => {}
                _ => anyhow::bail!("Unknown alignment action"),
            }
        }
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let label = op["label"].as_str().unwrap();
        let frame = format!("artifacts/native-slider-alignment-{style}-{mode}-{name}-{label}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":label,"frame":frame,"state":read(&ui).await?}));
    }
    let exe = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!("artifacts/native-slider-alignment-{style}-{mode}-{name}.json"),
        serde_json::to_vec_pretty(&json!({
         "style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"full_component_parity":false,
         "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../../tests/fixtures/slider-alignment-browser.json"))),
         "native_executable_sha256":format!("{:x}",Sha256::digest(exe)),
        }))?,
    )?;
    Ok(())
}
