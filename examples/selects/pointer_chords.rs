//! Replay the browser's mouse chords through Windows scene input and semantic snapshots.
use anyhow::{Context, ensure};
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use serde_json::Value;
use std::time::Duration;

const TRIGGER: &str = "light-selected-trigger";

pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-pointer-chords")
        .step("browser mouse chord states", move |ui| run(ui, style))
}

async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let name = std::env::var("SHADCN_SELECT_POINTER_CHORD")?;
    let reference: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-pointer-chords.json"
    ))?;
    let case = reference
        .iter()
        .find(|case| case["id"] == name)
        .context("unknown Select mouse chord")?;
    let start = case["start"]
        .as_str()
        .context("missing chord start target")?;
    let actions = case["actions"]
        .as_array()
        .context("missing chord actions")?;
    let states = case["states"].as_array().context("missing chord states")?;
    ensure!(actions.len() == states.len(), "incomplete chord reference");

    ui.wait_for_id(TRIGGER).visible().await?;
    if !start.starts_with("trigger") {
        ui.find_by_id(TRIGGER).await?.focus().await?;
        ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
        ui.wait_for_id("light-selected-content").visible().await?;
    }
    let mut point = target(&ui, start).await?;
    ui.move_mouse(point).await?;

    for (action, expected) in actions.iter().zip(states) {
        let action = action.as_str().context("invalid chord action")?;
        if action == "hold" {
            std::thread::sleep(Duration::from_millis(480));
        } else if let Some((button, down)) = mouse_transition(action) {
            if down {
                ui.mouse_down_at(point, button).await?;
            } else {
                ui.mouse_up_at(point, button).await?;
            }
        } else {
            point = target(&ui, action).await?;
            ui.move_mouse(point).await?;
        }
        std::thread::sleep(Duration::from_millis(24));
        let snapshot = ui.semantics_snapshot().await?;
        let trigger = snapshot
            .unique_node_by_automation_id(TRIGGER)
            .context("missing Select trigger")?;
        let expanded = Some(expected == "open");
        let value = if expected == "blueberry" {
            "Blueberry"
        } else {
            "Banana"
        };
        ensure!(
            trigger.expanded == expanded
                && matches!(&trigger.value, Some(AutomationValue::Text(text)) if text == value),
            "{style}/{name} after {action}: expected {expected}, got expanded={:?}, value={:?}",
            trigger.expanded,
            trigger.value
        );
    }
    ui.reset_input().await?;
    println!(
        "{style}/{name} matched {} pointer chord states",
        states.len()
    );
    Ok(())
}

fn mouse_transition(action: &str) -> Option<(MouseButton, bool)> {
    let (button, down) = if let Some(button) = action.strip_suffix('+') {
        (button, true)
    } else {
        (action.strip_suffix('-')?, false)
    };
    let button = match button {
        "left" => MouseButton::Left,
        "right" => MouseButton::Right,
        "middle" => MouseButton::Middle,
        _ => return None,
    };
    Some((button, down))
}

async fn target(ui: &UiAutomation, name: &str) -> anyhow::Result<(f32, f32)> {
    if name == "outside" {
        return Ok((697., 726.));
    }
    let id = if name.starts_with("trigger") {
        TRIGGER.to_owned()
    } else {
        format!("light-selected-{name}")
    };
    ui.wait_for_id(&id).visible().await?;
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = snapshot
        .unique_node_by_automation_id(&id)
        .with_context(|| format!("missing Select mouse target {id}"))?
        .bounds;
    let (x, y) = bounds.center().context("empty Select mouse target")?;
    let y = match name {
        "trigger-edge" => bounds.y + bounds.height - 3.,
        "trigger-nudge" => bounds.y + bounds.height - 1.,
        _ => y,
    };
    Ok((x, y))
}
