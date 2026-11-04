//! Observe real native nodes and callbacks; no geometry is reconstructed from browser values.
use super::*;
use gfx_ui::{
    automation::AutomationSelector,
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::{AutomationBounds, AutomationValue, SemanticRole},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn rect(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn bounds(ui: &UiAutomation, id: &str) -> anyhow::Result<AutomationBounds> {
    Ok(ui.find_by_id(id).await?.snapshot().await?.bounds)
}
async fn point(ui: &UiAutomation, fraction: f32, vertical: bool) -> anyhow::Result<(f32, f32)> {
    let b = bounds(ui, "control").await?;
    Ok(if vertical {
        (b.x + b.width * 0.5, b.y + b.height * (1. - fraction))
    } else {
        (b.x + b.width * fraction, b.y + b.height * 0.5)
    })
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let status = snapshot
        .nodes
        .iter()
        .find(|n| n.automation_id.as_deref() == Some("status"))
        .ok_or_else(|| anyhow::anyhow!("Missing status"))?;
    let Some(AutomationValue::Text(text)) = &status.value else {
        anyhow::bail!("Missing status value")
    };
    let mut value: Value = serde_json::from_str(text)?;
    for id in ["slider", "control", "track", "range"] {
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(id))
            .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?;
        let b = rect(node.bounds);
        value[if id == "slider" { "root" } else { id }] = if id == "track" || id == "range" {
            json!({"box":b})
        } else {
            b
        };
    }
    value["thumbs"]=Value::Array(snapshot.nodes.iter().filter(|n|n.role==SemanticRole::Slider).map(|n|json!({"box":rect(n.bounds),"now":match &n.value {Some(AutomationValue::Number(v))=>Some(*v),_=>None},"disabled":n.disabled,"focused":n.focused})).collect());
    Ok(value)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../tests/fixtures/slider-cases.json"))?;
    let spec = cases
        .iter()
        .find(|c| c["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Unknown case"))?;
    let vertical = spec["orientation"] == "vertical";
    let initially_disabled = spec["disabled"] == true;
    let prefix = format!("artifacts/native-slider-{style}-{mode}-{name}");
    ui.wait_for_id("slider").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    let mut phases = Vec::new();
    for op in [
        "initial",
        "right",
        "large-up",
        "end",
        "home-last",
        "track",
        "drag",
        "context",
        "css",
        "resize",
        "disabled",
        "blocked-track",
        "external",
    ] {
        let thumbs = ui
            .semantics_snapshot()
            .await?
            .nodes
            .into_iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .collect::<Vec<_>>();
        if matches!(op, "right" | "large-up" | "end" | "home-last")
            && !thumbs.is_empty()
            && !initially_disabled
        {
            let index = if op == "home-last" {
                thumbs.len() - 1
            } else {
                0
            };
            ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(index))
                .await?
                .focus()
                .await?;
            if op == "large-up" {
                ui.set_modifiers(ModifiersState::SHIFT).await?;
            }
            ui.press_key(Key::Named(match op {
                "right" => NamedKey::ArrowRight,
                "large-up" => NamedKey::ArrowUp,
                "end" => NamedKey::End,
                _ => NamedKey::Home,
            }))
            .await?;
            ui.set_modifiers(ModifiersState::empty()).await?;
        } else if op == "track" || op == "blocked-track" {
            ui.click(
                point(&ui, if op == "track" { 0.6 } else { 0.2 }, vertical).await?,
                MouseButton::Left,
            )
            .await?;
        } else if op == "drag" && !thumbs.is_empty() && !initially_disabled {
            let b = thumbs[0].bounds;
            let from = (b.x + b.width * 0.5, b.y + b.height * 0.5);
            let to = point(&ui, 0.9, vertical).await?;
            ui.move_mouse(from).await?;
            ui.mouse_down(MouseButton::Left).await?;
            for step in 1..=5 {
                let t = step as f32 / 5.;
                ui.move_mouse((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t))
                    .await?;
            }
            ui.mouse_up(MouseButton::Left).await?;
        } else if matches!(op, "context" | "css" | "resize" | "disabled" | "external") {
            ui.find_by_id(op).await?.click().await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    let hash = format!(
        "{:x}",
        Sha256::digest(std::fs::read("tests/fixtures/slider-window-browser.json")?)
    );
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"reference_sha256":hash,"full_component_parity":false,"not_yet_covered":["form entries and reset","hidden input step sanitization","locale and value text","data attributes and focus-visible","computed paint, motion and high DPI"]}),
        )?,
    )?;
    Ok(())
}
