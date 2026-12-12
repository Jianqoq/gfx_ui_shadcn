use super::Case;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationElement, AutomationSelector, UiAutomation},
    input::{Key, KeyCode, KeyInput, ModifiersState, NamedKey, PhysicalKey},
    semantics::{AutomationBounds, AutomationValue},
};
use serde_json::{Value, json};
use std::time::Duration;

const IDLE: Duration = Duration::from_secs(5);

async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("sonner.read").await?;
    let Some(AutomationValue::Text(report)) = ui.find_by_id("page").await?.snapshot().await?.value
    else {
        anyhow::bail!("Sonner report missing")
    };
    Ok(serde_json::from_str(&report)?)
}

fn bounds(value: AutomationBounds) -> Value {
    json!({"x":value.x, "y":value.y, "width":value.width, "height":value.height})
}

async fn save(ui: &UiAutomation, phase: &str, states: &mut Vec<Value>) -> anyhow::Result<Value> {
    ui.wait_until_idle(IDLE).await?;
    let report = read(ui).await?;
    let tree = ui.semantics_snapshot().await?;
    let focus = tree
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    let focus = if focus == Some("sonner-viewport") {
        Some("viewport")
    } else {
        focus
    };
    let mut rows = serde_json::Map::new();
    for id in report["ids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
    {
        let name = format!("sonner-{id}");
        let Some(row) = tree.unique_node_by_automation_id(&name) else {
            continue;
        };
        let mut parts = serde_json::Map::new();
        for part in ["title", "description", "close", "action", "cancel"] {
            let part_id = format!("sonner-{part}");
            let node = tree.nodes.iter().find(|node| {
                if node.automation_id.as_deref() != Some(part_id.as_str()) {
                    return false;
                }
                let mut parent = node.parent;
                while let Some(id) = parent {
                    if id == row.id {
                        return true;
                    }
                    parent = tree.node(id).and_then(|ancestor| ancestor.parent);
                }
                false
            });
            if let Some(node) = node {
                parts.insert(part.into(), bounds(node.bounds));
            }
        }
        rows.insert(id.into(), json!({"bounds": bounds(row.bounds), "visible": !row.disabled && row.visible, "parts": parts}));
    }
    let state = json!({"phase": phase, "rows": rows, "focus": focus});
    let key = Case::current().name;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-sonner-{key}-{phase}.png"))?;
    states.push(state.clone());
    Ok(state)
}

async fn hotkey(ui: &UiAutomation) -> anyhow::Result<()> {
    let key = Key::Character("t".into());
    ui.set_modifiers(ModifiersState::ALT).await?;
    ui.key(KeyInput::pressed(key.clone()).with_physical_key(PhysicalKey::Code(KeyCode::KeyT)))
        .await?;
    ui.key(KeyInput::released(key).with_physical_key(PhysicalKey::Code(KeyCode::KeyT)))
        .await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}

async fn part(ui: &UiAutomation, row: &str, part: &str) -> anyhow::Result<AutomationElement> {
    Ok(ui
        .find(AutomationSelector::by_id(format!("sonner-{part}")).within(format!("sonner-{row}")))
        .await?)
}

async fn normal(ui: &UiAutomation, states: &mut Vec<Value>) -> anyhow::Result<()> {
    ui.invoke_command("sonner.save").await?;
    ui.wait_for_id("sonner-save").visible().await?;
    anyhow::ensure!(save(ui, "single", states).await?["rows"]["save"]["parts"]["close"].is_null());
    ui.invoke_command("sonner.warn").await?;
    ui.wait_for_id("sonner-warning").visible().await?;
    ui.invoke_command("sonner.fail").await?;
    ui.wait_for_id("sonner-error").visible().await?;
    let collapsed = save(ui, "collapsed", states).await?;
    anyhow::ensure!(collapsed["rows"]["warning"]["visible"] == true);
    anyhow::ensure!(
        collapsed["rows"]["save"]["visible"] != true,
        "Visible limit"
    );
    let front = ui
        .find_by_id("sonner-error")
        .await?
        .snapshot()
        .await?
        .bounds;
    ui.move_mouse((front.x + 65.0, front.y + front.height / 2.0))
        .await?;
    let expanded = save(ui, "expanded", states).await?;
    anyhow::ensure!(
        expanded["rows"]["warning"]["bounds"]["y"].as_f64().unwrap()
            < collapsed["rows"]["warning"]["bounds"]["y"]
                .as_f64()
                .unwrap()
    );
    ui.invoke_command("sonner.update").await?;
    save(ui, "updated", states).await?;
    part(ui, "error", "close").await?.click().await?;
    ui.wait_for_id_absent("sonner-error").await?;
    anyhow::ensure!(read(ui).await?["counts"] == json!([0, 0, 1, 0]));
    ui.find_by_id("outside").await?.click().await?;
    ui.move_mouse((4.0, 4.0)).await?;
    let promoted = save(ui, "promoted", states).await?;
    anyhow::ensure!(
        promoted["rows"]["save"]["visible"] == true,
        "Old row did not promote"
    );
    hotkey(ui).await?;
    let keyboard = save(ui, "keyboard", states).await?;
    anyhow::ensure!(keyboard["focus"] == "viewport", "Alt+T focus: {keyboard}");
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    let escaped = save(ui, "escape", states).await?;
    anyhow::ensure!(escaped["focus"] == "viewport");
    anyhow::ensure!(
        escaped["rows"]["save"]["bounds"] == promoted["rows"]["save"]["bounds"],
        "Escape did not collapse the stack"
    );
    hotkey(ui).await?;
    ui.wait_until_idle(IDLE).await?;
    part(ui, "save", "action").await?.click().await?;
    anyhow::ensure!(read(ui).await?["counts"] == json!([1, 0, 1, 0]));
    anyhow::ensure!(
        ui.find_by_id("sonner-save")
            .await?
            .snapshot()
            .await?
            .visible
    );
    part(ui, "save", "action").await?.click().await?;
    ui.wait_for_id_absent("sonner-save").await?;
    part(ui, "warning", "cancel").await?.click().await?;
    ui.wait_for_id_absent("sonner-warning").await?;
    anyhow::ensure!(read(ui).await?["counts"] == json!([2, 1, 1, 0]));
    save(ui, "empty", states).await?;
    anyhow::ensure!(
        !ui.semantics_snapshot()
            .await?
            .nodes
            .iter()
            .any(|n| n.focused),
        "A later outside click replaced the empty focus origin of the notification stack"
    );
    Ok(())
}

async fn focused_origin(ui: &UiAutomation) -> anyhow::Result<()> {
    let outside = ui.find_by_id("outside").await?;
    outside.focus().await?;
    ui.invoke_command("sonner.fail").await?;
    ui.wait_for_id("sonner-error").visible().await?;
    hotkey(ui).await?;
    ui.wait_until_idle(IDLE).await?;
    anyhow::ensure!(
        ui.find_by_id("sonner-viewport")
            .await?
            .snapshot()
            .await?
            .focused
    );
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    part(ui, "error", "close").await?.click().await?;
    ui.wait_for_id_absent("sonner-error").await?;
    ui.wait_until_idle(IDLE).await?;
    anyhow::ensure!(
        outside.snapshot().await?.focused,
        "Lost the initial focus owner"
    );
    Ok(())
}

async fn edges(ui: &UiAutomation, motion: bool) -> anyhow::Result<()> {
    ui.invoke_command("sonner.custom").await?;
    ui.wait_for_id("sonner-custom-child").visible().await?;
    ui.invoke_command("sonner.clear").await?;
    ui.wait_for_id_absent("sonner-custom").await?;
    ui.invoke_command("sonner.swipe").await?;
    let swipe = ui.wait_for_id("sonner-swipe").visible().await?;
    ui.wait_until_idle(IDLE).await?;
    let frame = swipe.snapshot().await?.bounds;
    let start = (frame.x + 245.0, frame.y + frame.height * 0.5);
    ui.drag(start, (start.0 + 80.0, start.1), 5).await?;
    ui.wait_for_id_absent("sonner-swipe").await?;
    anyhow::ensure!(read(ui).await?["counts"] == json!([2, 1, 2, 0]));
    ui.move_mouse((4.0, 4.0)).await?;
    if motion {
        ui.invoke_command("sonner.loading").await?;
        ui.wait_for_id("sonner-loading").visible().await?;
        anyhow::ensure!(
            ui.wait_until_idle(Duration::from_millis(750))
                .await
                .is_err(),
            "Visible loading should animate"
        );
        ui.invoke_command("sonner.loaded").await?;
        ui.wait_until_idle(IDLE).await?;
        ui.invoke_command("sonner.clear").await?;
        ui.wait_for_id_absent("sonner-loading").await?;
    }
    ui.invoke_command("sonner.timed").await?;
    ui.wait_for_id("sonner-timed").visible().await?;
    // Use the final anchor's center while the entrance is in flight.
    ui.move_mouse((520.0, 510.0)).await?;
    anyhow::ensure!(
        ui.wait_for_id_absent("sonner-timed")
            .timeout(Duration::from_millis(1600))
            .await
            .is_err(),
        "Hover did not suspend timeout"
    );
    ui.move_mouse((4.0, 4.0)).await?;
    ui.wait_for_id_absent("sonner-timed").await?;
    anyhow::ensure!(read(ui).await?["counts"] == json!([2, 1, 2, 1]));
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_SONNER_FOCUS").is_some() {
        return focused_origin(&ui).await;
    }
    let case = Case::current();
    let mut states = Vec::new();
    if case.placement {
        ui.invoke_command("sonner.place").await?;
        for id in ["left", "center", "right"] {
            ui.wait_for_id(format!("sonner-{id}")).visible().await?;
        }
        save(&ui, "placement", &mut states).await?;
    } else {
        normal(&ui, &mut states).await?;
        if case.name == "nova-light-820" {
            edges(&ui, case.motion).await?;
        }
    }
    let variant = if case.placement { "-placement" } else { "" };
    std::fs::write(
        format!("artifacts/native-sonner-{}{}.json", case.name, variant),
        serde_json::to_vec_pretty(&states)?,
    )?;
    println!("{}{}: {} stable states", case.name, variant, states.len());
    Ok(())
}
