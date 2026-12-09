//! Actual native input, focus, retained identity and palette captures, using the official fixture.
use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, MouseButton, NamedKey},
};
use std::time::Duration;
pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-popup").step(
        "native selected alignment and keyboard selection",
        move |ui| async move {
            let case = std::env::var("SHADCN_SELECT_CASE").unwrap_or_else(|_| "selected".into());
            let mode = std::env::var("SHADCN_SELECT_MODE").unwrap_or_else(|_| "light".into());
            let id = format!("{mode}-{case}");
            let trigger = format!("{id}-trigger");
            let popup = format!("{id}-content");
            ui.wait_for_id(&trigger).visible().await?;
            if case == "disabled" {
                // A disabled native Trigger cannot be focused by the automation API.
                // Exercise pointer input through its on-screen bounds, then try entering
                // the tab order and opening it with the keyboard.
                let snapshot = ui.semantics_snapshot().await?;
                let node = snapshot.unique_node_by_automation_id(&trigger).unwrap();
                assert!(node.disabled && !node.focusable && !node.expandable);
                let bounds = node.bounds;
                let center = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
                ui.mouse_down_at(center, MouseButton::Left).await?;
                ui.mouse_up_at(center, MouseButton::Left).await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                ui.wait_for_id(&trigger)
                    .expanded(false)
                    .focused(false)
                    .await?;
                ui.wait_for_id(format!("{id}-case")).value("[]").await?;
                return complete(style, &mode, &case);
            }
            ui.find_by_id(&trigger).await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
            if ["readonly", "cancel-open"].contains(&case.as_str()) {
                ui.wait_for_id(&trigger).expanded(false).await?;
            } else {
                ui.wait_for_id(&trigger).expanded(true).await?;
                ui.wait_for_id(&popup).visible().await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let open = ui.semantics_snapshot().await?;
                let identity = open.unique_node_by_automation_id(&popup).unwrap().id;
                let prefix = format!("artifacts/native-select-popup-{style}-{mode}-{case}");
                std::fs::write(
                    format!("{prefix}.json"),
                    serde_json::to_string_pretty(&super::capture::metrics(&open))?,
                )?;
                ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                if ["selected", "controlled", "cancel-value", "multiple"].contains(&case.as_str()) {
                    ui.wait_for_id(format!("{id}-banana")).focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                    ui.wait_for_id(format!("{id}-blueberry"))
                        .focused(true)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    let expected = if case == "multiple" {
                        "Apple, Banana, Blueberry"
                    } else if case == "selected" {
                        "Blueberry"
                    } else {
                        "Banana"
                    };
                    ui.wait_for_id(&trigger).value(expected).await?;
                    if case != "multiple" {
                        ui.wait_for_id(&trigger).expanded(false).await?;
                        ui.wait_for_id(&trigger).focused(true).await?;
                        ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                        ui.wait_for_id(&popup).visible().await?;
                        assert_eq!(
                            ui.semantics_snapshot()
                                .await?
                                .unique_node_by_automation_id(&popup)
                                .unwrap()
                                .id,
                            identity
                        );
                    }
                }
                ui.press_key(Key::Named(NamedKey::Escape)).await?;
                ui.wait_for_id(&trigger).expanded(false).await?;
                ui.wait_for_id(&trigger).focused(true).await?;
            }
            complete(style, &mode, &case)
        },
    )
}

fn complete(style: &str, mode: &str, case: &str) -> anyhow::Result<()> {
    let report = serde_json::json!({
        "case": case,
        "style": style,
        "mode": mode,
        "all_assertions_completed": true,
    });
    std::fs::write(
        format!("artifacts/native-select-popup-{style}-{mode}-{case}-completed.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    Ok(())
}
