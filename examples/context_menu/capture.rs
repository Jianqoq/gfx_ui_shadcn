use super::{Case, scene::EVENTS};
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, ModifiersState, MouseButton, NamedKey},
    },
};
use serde_json::{Value, json};
use std::time::Duration;

const POINT: (f32, f32) = (105.0, 64.0);
const EDGE: (f32, f32) = (603.0, 381.0);

async fn key(ui: &UiAutomation, name: NamedKey) -> anyhow::Result<()> {
    ui.press_key(Key::Named(name)).await?;
    Ok(())
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let focus = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    let nodes: Vec<_> = snapshot.nodes.iter().filter_map(|node| {
        let id = node.automation_id.as_deref()?;
        let bounds = node.bounds;
        Some(json!({
            "id": id, "role": format!("{:?}",node.role), "visible": node.visible,
            "checked": node.checked, "expanded": node.expanded, "disabled": node.disabled,
            "modal": node.modal, "focusable": node.focusable, "clickable": node.clickable,
            "invokable": node.invokable,
            "labelledBy": node.labelled_by.first().and_then(|label| snapshot.node(*label)).and_then(|n| n.automation_id.as_deref()),
            "box": {"x": bounds.x, "y": bounds.y, "width": bounds.width, "height": bounds.height},
        }))
    }).collect();
    phases.push(json!({
        "phase": phase, "focus": focus, "nodes": nodes,
        "events": &*EVENTS.lock().expect("context menu journal"),
    }));
    if case.direction == Direction::Ltr && matches!(phase, "right-open" | "submenu" | "edge-open") {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-context-menu-{}-{}-{phase}.png",
            case.style, case.mode
        ))?;
    }
    Ok(())
}

async fn exercise(ui: &UiAutomation, case: &Case, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    let zone = ui.wait_for_id("zone").visible().await?;
    let outside = ui
        .find_by_id("outside")
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .expect("outside bounds");
    let (open, back) = if case.direction == Direction::Rtl {
        (NamedKey::ArrowLeft, NamedKey::ArrowRight)
    } else {
        (NamedKey::ArrowRight, NamedKey::ArrowLeft)
    };
    record(ui, phases, case, "closed").await?;
    ui.click((192.0, 114.0), MouseButton::Left).await?;
    record(ui, phases, case, "left-click").await?;
    ui.mouse_down_at(POINT, MouseButton::Right).await?;
    record(ui, phases, case, "right-down").await?;
    ui.mouse_up(MouseButton::Right).await?;
    ui.wait_for_id("menu").visible().await?;
    record(ui, phases, case, "right-open").await?;
    ui.find_by_id("copy").await?.hover().await?;
    record(ui, phases, case, "hover").await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "row-tab").await?;
    key(ui, NamedKey::ArrowDown).await?;
    key(ui, NamedKey::Enter).await?;
    record(ui, phases, case, "disabled").await?;
    key(ui, NamedKey::ArrowDown).await?;
    record(ui, phases, case, "destructive").await?;
    key(ui, NamedKey::ArrowDown).await?;
    key(ui, NamedKey::Space).await?;
    record(ui, phases, case, "checkbox").await?;
    key(ui, NamedKey::End).await?;
    ui.press_key(Key::Character("a".into())).await?;
    key(ui, NamedKey::Enter).await?;
    record(ui, phases, case, "radio").await?;
    key(ui, NamedKey::End).await?;
    key(ui, open).await?;
    record(ui, phases, case, "submenu").await?;
    key(ui, back).await?;
    record(ui, phases, case, "submenu-back").await?;
    key(ui, open).await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "submenu-escape").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "escape").await?;
    ui.click(EDGE, MouseButton::Right).await?;
    record(ui, phases, case, "edge-open").await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "tab").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "edge-escape").await?;
    zone.focus().await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let shift_f10 = key(ui, NamedKey::F10).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    shift_f10?;
    record(ui, phases, case, "keyboard").await?;
    key(ui, NamedKey::Escape).await?;
    ui.wait_for_id_absent("menu").await?;
    zone.focus().await?;
    key(ui, NamedKey::ContextMenu).await?;
    record(ui, phases, case, "context-key").await?;
    key(ui, NamedKey::Escape).await?;
    ui.wait_for_id_absent("menu").await?;
    ui.click((192.0, 114.0), MouseButton::Right).await?;
    ui.wait_for_id("menu").visible().await?;
    record(ui, phases, case, "child-right").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "child-return").await?;
    ui.click(POINT, MouseButton::Right).await?;
    ui.wait_for_id("menu").visible().await?;
    ui.click(outside, MouseButton::Left).await?;
    record(ui, phases, case, "outside").await?;
    ui.click(POINT, MouseButton::Right).await?;
    ui.wait_for_id("menu").visible().await?;
    key(ui, NamedKey::End).await?;
    key(ui, open).await?;
    ui.wait_for_id("submenu").visible().await?;
    ui.click((61.0, 184.0), MouseButton::Right).await?;
    record(ui, phases, case, "second-right").await?;
    if ui.find_by_id("menu").await.is_ok() {
        key(ui, NamedKey::Escape).await?;
        ui.wait_for_id_absent("menu").await?;
    }
    ui.invoke_command("context.disable").await?;
    ui.click(POINT, MouseButton::Right).await?;
    record(ui, phases, case, "root-disabled").await?;
    ui.invoke_command("context.enable").await?;
    ui.click(POINT, MouseButton::Right).await?;
    ui.wait_for_id("menu").visible().await?;
    ui.invoke_command("context.disable").await?;
    record(ui, phases, case, "disabled-open").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "disabled-escape").await?;
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_MENU_ACTIONS").is_some() {
        ui.wait_for_id("zone").visible().await?;
        ui.click(POINT, MouseButton::Right).await?;
        ui.wait_for_id("menu").visible().await?;
        ui.find_by_id("copy").await?.hover().await?;
        ui.wait_for_id("copy").focused(true).await?;
        for c in ["s", "h", "o", "w"] {
            ui.press_key(Key::Character(c.into())).await?;
        }
        let grid = ui.wait_for_id("grid").focused(true).await?;
        key(&ui, NamedKey::Space).await?;
        ui.press_key(Key::Character("g".into())).await?;
        anyhow::ensure!(
            grid.snapshot().await?.checked == Some(true),
            "search toggled Show grid"
        );
        // MenuRoot expires sooner than Select. Space goes back to activation.
        std::thread::sleep(Duration::from_millis(600));
        key(&ui, NamedKey::Space).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        anyhow::ensure!(
            grid.snapshot().await?.checked == Some(false),
            "expired search swallowed Space"
        );
        return Ok(());
    }
    let case = Case::current();
    let mut phases = Vec::new();
    let result = exercise(&ui, &case, &mut phases).await;
    let direction = if case.direction == Direction::Rtl {
        "rtl"
    } else {
        "ltr"
    };
    std::fs::write(
        format!(
            "artifacts/native-context-menu-{}-{}-{direction}.json",
            case.style, case.mode
        ),
        serde_json::to_vec_pretty(&phases)?,
    )?;
    result
}
