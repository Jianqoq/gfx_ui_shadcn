use super::{Choice, scene::EVENTS};
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, ModifiersState, MouseButton, NamedKey},
    },
};
use serde_json::{Value, json};
use std::time::Duration;

async fn key(ui: &UiAutomation, name: NamedKey) -> anyhow::Result<()> {
    ui.press_key(Key::Named(name)).await?;
    Ok(())
}
async fn record(
    ui: &UiAutomation,
    report: &mut Vec<Value>,
    choice: &Choice,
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
            "id":id, "role": format!("{:?}",node.role), "visible":node.visible,
            "expanded":node.expanded, "disabled":node.disabled, "checked":node.checked,
            "focusable":node.focusable, "clickable":node.clickable, "invokable":node.invokable,
            "labelledBy":node.labelled_by.first().and_then(|label| snapshot.node(*label)).and_then(|n| n.automation_id.as_deref()),
            "box":{"x":bounds.x,"y":bounds.y,"width":bounds.width,"height":bounds.height}
        }))
    }).collect();
    report.push(json!({ "phase":phase, "focus":focus, "nodes":nodes, "events": &*EVENTS.lock().expect("event journal") }));
    if choice.direction == Direction::Ltr
        && choice.modal
        && matches!(phase, "pointer-open" | "destructive-key" | "submenu-key")
    {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-dropdown-menu-{}-{}-{phase}.png",
            choice.style, choice.mode
        ))?;
    }
    Ok(())
}

async fn exercise(
    ui: &UiAutomation,
    choice: &Choice,
    report: &mut Vec<Value>,
) -> anyhow::Result<()> {
    ui.wait_for_id("trigger").visible().await?;
    let trigger = ui.find_by_id("trigger").await?;
    let outside = ui
        .find_by_id("outside")
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .expect("outside position");
    let (open, back) = if choice.direction == Direction::Rtl {
        (NamedKey::ArrowLeft, NamedKey::ArrowRight)
    } else {
        (NamedKey::ArrowRight, NamedKey::ArrowLeft)
    };
    record(ui, report, choice, "closed").await?;
    trigger.click().await?;
    record(ui, report, choice, "pointer-open").await?;
    ui.find_by_id("copy").await?.hover().await?;
    record(ui, report, choice, "pointer-highlight").await?;
    key(ui, NamedKey::ArrowDown).await?;
    record(ui, report, choice, "disabled-key").await?;
    key(ui, NamedKey::Enter).await?;
    record(ui, report, choice, "disabled-enter").await?;
    key(ui, NamedKey::ArrowDown).await?;
    record(ui, report, choice, "destructive-key").await?;
    key(ui, NamedKey::ArrowDown).await?;
    key(ui, NamedKey::Space).await?;
    record(ui, report, choice, "checkbox-toggle").await?;
    key(ui, NamedKey::End).await?;
    ui.press_key(Key::Character("a".into())).await?;
    record(ui, report, choice, "typeahead").await?;
    key(ui, NamedKey::Enter).await?;
    record(ui, report, choice, "radio-select").await?;
    key(ui, NamedKey::End).await?;
    key(ui, open).await?;
    record(ui, report, choice, "submenu-key").await?;
    key(ui, back).await?;
    record(ui, report, choice, "submenu-back").await?;
    key(ui, open).await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, report, choice, "submenu-escape").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, report, choice, "root-escape").await?;
    trigger.focus().await?;
    key(ui, NamedKey::ArrowUp).await?;
    record(ui, report, choice, "keyboard-last").await?;
    key(ui, NamedKey::ArrowDown).await?;
    record(ui, report, choice, "keyboard-wrap").await?;
    key(ui, NamedKey::Enter).await?;
    record(ui, report, choice, "activate").await?;
    trigger.click().await?;
    ui.wait_for_id("more").visible().await?;
    // Visibility precedes stable geometry during the entrance transition.
    // Match the browser locator by resolving the pointer target after that transition.
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.find_by_id("more").await?.hover().await?;
    ui.wait_for_id("submenu").visible().await?;
    record(ui, report, choice, "submenu-hover").await?;
    ui.find_by_id("export").await?.click().await?;
    record(ui, report, choice, "submenu-activate").await?;
    trigger.click().await?;
    ui.wait_for_id("menu").visible().await?;
    ui.click(outside, MouseButton::Left).await?;
    record(ui, report, choice, "outside").await?;
    // Press immediately after the menu becomes visible, even with rows still mounting.
    // Waiting for idle before the press would hide a missing dismissal scope.
    let outside = report.last().expect("outside press recorded");
    let target = if choice.modal { "trigger" } else { "outside" };
    anyhow::ensure!(
        outside["focus"] == target
            && !outside["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|node| node["id"] == "menu"),
        "outside press did not close the menu and focus {target}: {outside}"
    );
    trigger.click().await?;
    ui.wait_for_id("menu").visible().await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, report, choice, "tab").await?;
    trigger.click().await?;
    ui.wait_for_id("copy").visible().await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.find_by_id("copy").await?.hover().await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let reverse = key(ui, NamedKey::Tab).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    reverse?;
    record(ui, report, choice, "shift-tab").await?;
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_DROPDOWN_PRESS").is_some() {
        return super::press::run(ui).await;
    }
    if super::actions::enabled() {
        return super::actions::run(ui).await;
    }
    let choice = Choice::read();
    let mut report = Vec::new();
    let result = exercise(&ui, &choice, &mut report).await;
    std::fs::write(
        format!("artifacts/native-dropdown-menu-{}.json", choice.name()),
        serde_json::to_vec_pretty(&report)?,
    )?;
    result
}
