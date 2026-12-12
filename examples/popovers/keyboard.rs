//! Replay the official trigger and portal focus sequence in a real window.
use super::scenario::value;
use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, ModifiersState, NamedKey},
};
use std::time::Duration;

pub fn build(kind: &'static str) -> AutomationScenario {
    AutomationScenario::new("popover-keyboard").step(
        "traverse both sides of the trigger",
        move |ui| async move {
            let traces: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(
                "artifacts/browser-popovers-keyboard.json",
            )?)?;
            let steps = traces[kind].as_array().expect("missing browser trace");
            ui.wait_for_id("trigger").visible().await?;
            ui.find_by_id("trigger").await?.focus().await?;
            for step in steps {
                if let Some(id) = step["click"].as_str() {
                    ui.find_by_id(id).await?.click().await?;
                } else {
                    let key = step["key"].as_str().unwrap();
                    let named = match key {
                        "Enter" => NamedKey::Enter,
                        "Escape" => NamedKey::Escape,
                        "Space" => NamedKey::Space,
                        "Tab" | "Shift+Tab" => NamedKey::Tab,
                        _ => anyhow::bail!("unexpected key {key}"),
                    };
                    if key == "Shift+Tab" {
                        ui.set_modifiers(ModifiersState::SHIFT).await?;
                    }
                    ui.press_key(Key::Named(named)).await?;
                    ui.set_modifiers(ModifiersState::empty()).await?;
                }
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                let focus = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.focused)
                    .and_then(|n| n.automation_id.as_deref());
                assert_eq!(focus, step["focus"].as_str(), "focus after {step}");
                assert_eq!(
                    value(&snapshot, "events"),
                    step["events"].as_str(),
                    "events after {step}"
                );
                assert_eq!(
                    snapshot.unique_node_by_automation_id("content").is_some(),
                    step["open"].as_bool().unwrap(),
                    "popup after {step}"
                );
            }
            Ok(())
        },
    )
}
