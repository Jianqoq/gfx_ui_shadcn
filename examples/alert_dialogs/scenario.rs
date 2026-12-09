//! Confirm real focus trapping, forced policies, non-closing Action and explicit Cancel.
#[path = "../support/popup_trigger.rs"]
mod popup_trigger;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::SemanticRole,
};
use popup_trigger::assert_trigger;
use std::time::Duration;
pub fn build(width: u32, prefix: String, kind: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-alert-dialog").step(
        "source confirmation semantics",
        move |ui| {
            let prefix = prefix.clone();
            async move {
                ui.wait_for_id("trigger").visible().await?;
                assert_trigger(&ui.semantics_snapshot().await?, "trigger", None);
                ui.find_by_id("trigger").await?.click().await?;
                if kind == "controlled" {
                    ui.wait_for_id("events")
                        .value("true:trigger-press;")
                        .await?;
                    assert!(
                        !ui.semantics_snapshot()
                            .await?
                            .nodes
                            .iter()
                            .any(|n| n.role == SemanticRole::AlertDialog)
                    );
                    let snapshot = ui.semantics_snapshot().await?;
                    assert_trigger(&snapshot, "trigger", None);
                    record_case(&prefix, kind, &snapshot)?;
                    return Ok(());
                }
                ui.wait_for_id("phase").value("open").await?;
                if kind == "rich" {
                    return rich_description(&ui, &prefix).await;
                }
                ui.wait_for_id("cancel").focused(true).await?;
                // Match the official narrow capture's focus after its non-closing Action click.
                if width < 640 {
                    ui.find_by_id("action").await?.click().await?;
                    ui.wait_for_id("phase").value("action:1").await?;
                }
                ui.move_mouse((width as f32 - 10.0, 700.0)).await?;
                ui.render_frame().await?;
                let snapshot = ui.semantics_snapshot().await?;
                let content = snapshot.unique_node_by_automation_id("content").unwrap();
                assert_eq!(content.role, SemanticRole::AlertDialog);
                assert!(snapshot.unique_node_by_automation_id("trigger").is_none());
                assert_eq!(
                    snapshot
                        .nodes
                        .iter()
                        .filter(|n| n.role == SemanticRole::Button && n.focusable)
                        .count(),
                    2
                );
                std::fs::write(
                    format!("{prefix}.json"),
                    serde_json::to_string_pretty(&super::super::capture::metrics(&snapshot))?,
                )?;
                ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                ui.mouse_down_at((10.0, 700.0), MouseButton::Left).await?;
                ui.mouse_up_at((10.0, 700.0), MouseButton::Left).await?;
                assert!(
                    ui.semantics_snapshot()
                        .await?
                        .unique_node_by_automation_id("content")
                        .is_some()
                );
                ui.find_by_id("action").await?.click().await?;
                ui.wait_for_id("phase")
                    .value(if width < 640 { "action:2" } else { "action:1" })
                    .await?;
                assert!(
                    ui.semantics_snapshot()
                        .await?
                        .unique_node_by_automation_id("content")
                        .is_some()
                );
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.wait_for_id("cancel").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Escape)).await?;
                if kind == "veto" {
                    ui.wait_for_id("phase").visible().await?;
                    assert!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("content")
                            .is_some()
                    );
                    ui.find_by_id("cancel").await?.click().await?;
                    assert!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("content")
                            .is_some()
                    );
                    record_case(&prefix, kind, &ui.semantics_snapshot().await?)?;
                    return Ok(());
                }
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.wait_for_id("trigger").focused(true).await?;
                assert!(
                    ui.semantics_snapshot()
                        .await?
                        .unique_node_by_automation_id("content")
                        .is_none()
                );
                ui.find_by_id("trigger").await?.click().await?;
                ui.wait_for_id("phase").value("open").await?;
                ui.find_by_id("cancel").await?.click().await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.wait_for_id("trigger").focused(true).await?;
                ui.wait_for_id("events")
                    .value(
                        "true:trigger-press;false:escape-key;true:trigger-press;false:close-press;",
                    )
                    .await?;
                let closed = ui.semantics_snapshot().await?;
                assert_trigger(&closed, "trigger", None);
                record_case(&prefix, kind, &closed)?;
                Ok(())
            }
        },
    )
}

async fn rich_description(ui: &UiAutomation, prefix: &str) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let dialog = snapshot.unique_node_by_automation_id("content").unwrap();
    let description = snapshot
        .unique_node_by_automation_id("description")
        .unwrap();
    let link = snapshot
        .nodes
        .iter()
        .find(|node| node.role == SemanticRole::Link)
        .unwrap();
    assert_eq!(dialog.described_by, [description.id]);
    assert_eq!(
        description.name.as_deref(),
        Some("Read the removal policy before you continue.")
    );
    assert_eq!(link.name.as_deref(), Some("removal policy"));
    assert!(
        link.focused && link.invokable,
        "the composed link is the first Tab stop"
    );
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.wait_for_id("phase").value("open").await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("phase")
        .value("link:#removal-policy")
        .await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("cancel").focused(true).await?;
    let bounds = link.bounds;
    ui.move_mouse((
        bounds.x + bounds.width / 2.0,
        bounds.y + bounds.height / 2.0,
    ))
    .await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "x": bounds.x, "y": bounds.y, "width": bounds.width, "height": bounds.height
        }))?,
    )?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id("trigger").focused(true).await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    assert!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("content")
            .is_none()
    );
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("phase").value("open").await?;
    let reopened = ui.semantics_snapshot().await?;
    let new_link = reopened
        .nodes
        .iter()
        .find(|node| node.role == SemanticRole::Link)
        .unwrap();
    assert!(new_link.focused && new_link.id != link.id);
    ui.find_by_id("cancel").await?.click().await?;
    ui.wait_for_id("trigger").focused(true).await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    record_case(prefix, "rich", &ui.semantics_snapshot().await?)
}

fn record_case(
    prefix: &str,
    kind: &str,
    snapshot: &gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot,
) -> anyhow::Result<()> {
    let events = snapshot
        .unique_node_by_automation_id("events")
        .and_then(|n| match &n.value {
            Some(gfx_ui_shadcn::gfx_ui::semantics::AutomationValue::Text(value)) => {
                Some(value.as_str())
            }
            _ => None,
        });
    let open = snapshot.unique_node_by_automation_id("content").is_some();
    std::fs::write(
        format!("{prefix}-state.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"kind":kind,"open":open,"events":events}),
        )?,
    )?;
    Ok(())
}
