use super::{Case, scene::EVENTS};
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, MouseButton, NamedKey},
        semantics::SemanticOrientation,
    },
    menubar::Orientation,
};
use serde_json::{Value, json};
use std::time::Duration;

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
    let expected_focus = match phase {
        "keyboard-open" => Some("open"),
        "keyboard-switch" if case.orientation == Orientation::Horizontal => Some("edit-menu"),
        _ => None,
    };
    if let Some(expected) = expected_focus {
        anyhow::ensure!(
            focus == Some(expected),
            "{phase} should focus {expected} before any further input, got {focus:?}"
        );
    }
    let nodes: Vec<_> = snapshot
        .nodes
        .iter()
        .filter_map(|node| {
            let id = node.automation_id.as_deref()?;
            let b = node.bounds;
            Some(json!({
                "id": id, "role": format!("{:?}", node.role),
                "checked": node.checked, "expanded": node.expanded, "disabled": node.disabled,
                "visible": node.visible, "focusable": node.focusable, "invokable": node.invokable,
                "orientation": node.orientation.map(|axis| match axis {
                    SemanticOrientation::Horizontal => "horizontal",
                    SemanticOrientation::Vertical => "vertical",
                }),
                "labelledBy": node.labelled_by.first().and_then(|id| snapshot.node(*id))
                    .and_then(|n| n.automation_id.as_deref()),
                "box": {"x": b.x, "y": b.y, "width": b.width, "height": b.height},
            }))
        })
        .collect();
    phases.push(json!({"phase": phase, "focus": focus, "nodes": nodes,
        "events": &*EVENTS.lock().expect("menubar journal"),
    }));
    if case.direction == Direction::Ltr
        && case.orientation == Orientation::Horizontal
        && case.modal
        && matches!(phase, "keyboard-open" | "submenu" | "hover-edit")
    {
        let palette = if case.inverted { "-inverted" } else { "" };
        let glass = if case.translucent { "-glass" } else { "" };
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-menubar-{}-{}{palette}{glass}-{phase}.png",
            case.style, case.mode,
        ))?;
    }
    Ok(())
}

async fn exercise(ui: &UiAutomation, case: &Case, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    let file = ui.wait_for_id("file").visible().await?;
    let point = file.snapshot().await?.bounds.center().expect("File bounds");
    let vertical = case.orientation == Orientation::Vertical;
    let inline = if case.direction == Direction::Rtl {
        NamedKey::ArrowLeft
    } else {
        NamedKey::ArrowRight
    };
    let next = if vertical {
        NamedKey::ArrowDown
    } else {
        inline
    };
    let open = if vertical {
        inline
    } else {
        NamedKey::ArrowDown
    };
    record(ui, phases, case, "closed").await?;
    ui.find_by_id("before").await?.focus().await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "tab").await?;
    for phase in ["next", "skip-disabled", "wrap"] {
        key(ui, next).await?;
        record(ui, phases, case, phase).await?;
    }
    key(ui, NamedKey::Home).await?;
    record(ui, phases, case, "home").await?;
    key(ui, open).await?;
    record(ui, phases, case, "keyboard-open").await?;
    key(ui, NamedKey::End).await?;
    record(ui, phases, case, "last-item").await?;
    key(ui, inline).await?;
    record(ui, phases, case, "submenu").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "submenu-escape").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "escape").await?;
    file.hover().await?;
    ui.mouse_down_at(point, MouseButton::Left).await?;
    record(ui, phases, case, "pointer-down").await?;
    ui.mouse_up(MouseButton::Left).await?;
    record(ui, phases, case, "pointer-open").await?;
    ui.find_by_id("edit").await?.hover().await?;
    record(ui, phases, case, "hover-edit").await?;
    if let Ok(grid) = ui.find_by_id("grid").await {
        grid.click().await?;
    }
    record(ui, phases, case, "checkbox").await?;
    if let Ok(spacious) = ui.find_by_id("spacious").await {
        spacious.click().await?;
    }
    record(ui, phases, case, "radio").await?;
    ui.find_by_id("help").await?.hover().await?;
    record(ui, phases, case, "hover-help").await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "exit-tab").await?;
    ui.click(point, MouseButton::Left).await?;
    record(ui, phases, case, "reopen").await?;
    key(ui, inline).await?;
    record(ui, phases, case, "keyboard-switch").await?;
    key(ui, NamedKey::Escape).await?;
    file.focus().await?;
    key(ui, NamedKey::Enter).await?;
    record(ui, phases, case, "enter-open").await?;
    let outside = ui
        .find_by_id("after")
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .expect("After bounds");
    ui.click(outside, MouseButton::Left).await?;
    record(ui, phases, case, "outside").await?;
    ui.click(point, MouseButton::Left).await?;
    record(ui, phases, case, "toggle-open").await?;
    ui.mouse_down_at(point, MouseButton::Left).await?;
    record(ui, phases, case, "toggle-held").await?;
    ui.mouse_up(MouseButton::Left).await?;
    record(ui, phases, case, "toggle-release").await?;
    ui.mouse_down_at(point, MouseButton::Left).await?;
    let item = ui.wait_for_id("open").visible().await?;
    let item = item.snapshot().await?.bounds.center().expect("Open bounds");
    // The actual pinned browser also waits beyond the 200 ms gesture threshold.
    std::thread::sleep(Duration::from_millis(220));
    ui.move_mouse(item).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.mouse_up(MouseButton::Left).await?;
    record(ui, phases, case, "drag-select").await?;
    ui.mouse_down_at(point, MouseButton::Left).await?;
    ui.wait_for_id("file-menu").visible().await?;
    ui.move_mouse((510., 310.)).await?;
    ui.mouse_up(MouseButton::Left).await?;
    record(ui, phases, case, "drag-cancel").await?;
    ui.invoke_command("menubar.disable").await?;
    ui.find_by_id("before").await?.focus().await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "bar-disabled").await?;
    Ok(())
}
async fn check_reconfigured_trigger(ui: &UiAutomation) -> anyhow::Result<()> {
    let file = ui.wait_for_id("file").visible().await?;
    file.focus().await?;
    key(ui, NamedKey::ArrowDown).await?;
    ui.wait_for_id("open").focused(true).await?;
    let forward = match Case::current().direction {
        Direction::Ltr => NamedKey::ArrowRight,
        Direction::Rtl => NamedKey::ArrowLeft,
    };
    key(ui, NamedKey::End).await?;
    ui.wait_for_id("more").focused(true).await?;
    key(ui, forward).await?;
    ui.wait_for_id("csv").focused(true).await?;
    key(ui, forward).await?;
    ui.wait_for_id("edit-menu").focused(true).await?;
    ui.wait_for_id_absent("export-menu").await?;
    ui.wait_for_id_absent("file-menu").await?;
    key(ui, NamedKey::Escape).await?;
    ui.wait_for_id("edit").focused(true).await?;
    file.click().await?;
    ui.wait_for_id("file-menu").visible().await?;
    key(ui, NamedKey::Escape).await?;
    ui.wait_for_id_absent("file-menu").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let journal = EVENTS.lock().expect("menubar journal");
    let authored: Vec<_> = journal
        .iter()
        .map(String::as_str)
        .filter(|entry| entry.starts_with("author:"))
        .collect();
    anyhow::ensure!(
        authored == ["author:key", "author:down", "author:click"]
            && !journal.iter().any(|entry| entry.starts_with("help:")),
        "reconfigured trigger dispatched {journal:?}"
    );
    Ok(())
}

async fn check_drag_selection(ui: &UiAutomation) -> anyhow::Result<()> {
    for (trigger, id) in [("file", "open"), ("file", "grid"), ("edit", "spacious")] {
        let button = ui.find_by_id(trigger).await?;
        button.hover().await?;
        let point = button.snapshot().await?.bounds.center().unwrap();
        ui.mouse_down_at(point, MouseButton::Left).await?;
        if id == "grid" {
            ui.wait_for_id("open").visible().await?;
            ui.find_by_id("edit").await?.hover().await?;
        }
        let item = ui.wait_for_id(id).visible().await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let node = item.snapshot().await?;
        if id != "open" {
            anyhow::ensure!(node.checked == Some(false));
        }
        std::thread::sleep(Duration::from_millis(220));
        ui.move_mouse(node.bounds.center().unwrap()).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        ui.mouse_up(MouseButton::Left).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        if id == "open" {
            ui.wait_for_id_absent("file-menu").await?;
            let journal = EVENTS.lock().expect("menubar journal");
            for entry in ["open:click", "open"] {
                anyhow::ensure!(
                    journal
                        .iter()
                        .filter(|event| event.as_str() == entry)
                        .count()
                        == 1,
                    "expected one {entry} on drag release, got {journal:?}"
                );
            }
            continue;
        }
        anyhow::ensure!(
            item.snapshot().await?.checked == Some(true),
            "drag did not select {id}"
        );
        key(ui, NamedKey::Escape).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
    }
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_MENU_ACTIONS").is_some() {
        check_reconfigured_trigger(&ui).await?;
        ui.find_by_id("edit").await?.click().await?;
        ui.wait_for_id("spacious").visible().await?;
        ui.find_by_id("spacious").await?.hover().await?;
        ui.wait_for_id("spacious").focused(true).await?;
        ui.press_key(Key::Character("g".into())).await?;
        let grid = ui.wait_for_id("grid").focused(true).await?;
        // Even when "g " matches no label, its Space belongs to the search.
        key(&ui, NamedKey::Space).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        anyhow::ensure!(
            grid.snapshot().await?.checked == Some(false),
            "search toggled Grid"
        );
        key(&ui, NamedKey::Escape).await?;
        ui.wait_for_id_absent("grid").await?;
        return check_drag_selection(&ui).await;
    }
    let case = Case::current();
    let mut phases = Vec::new();
    let result = exercise(&ui, &case, &mut phases).await;
    std::fs::write(
        format!("artifacts/native-menubar-{}.json", case.key()),
        serde_json::to_vec_pretty(&phases)?,
    )?;
    result
}
