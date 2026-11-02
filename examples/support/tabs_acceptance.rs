//! Real native window acceptance. Expectations come from the pinned browser scenes.
use super::{capture, env};
use gfx_ui_shadcn::gfx_ui::{
    self,
    app::Window,
    automation::{AutomationScenario, UiAutomation},
    build::{Widget, WidgetInit},
    input::{Key, ModifiersState, NamedKey},
    semantics::{AutomationSnapshot, SemanticRole},
};
use std::time::Duration;
fn reading(snapshot: &AutomationSnapshot) -> serde_json::Value {
    let focused = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.clone());
    let selected: Vec<_> = snapshot
        .nodes
        .iter()
        .filter(|n| n.role == SemanticRole::Tab && n.selected == Some(true))
        .filter_map(|n| n.automation_id.clone())
        .collect();
    let panels: Vec<_> = snapshot
        .nodes
        .iter()
        .filter(|n| n.role == SemanticRole::TabPanel)
        .filter_map(|n| n.automation_id.clone())
        .collect();
    let events = snapshot
        .unique_node_by_automation_id("events")
        .and_then(|n| n.value.as_ref())
        .and_then(|v| match v {
            gfx_ui::semantics::AutomationValue::Text(t) => {
                Some(serde_json::from_str::<serde_json::Value>(t).unwrap())
            }
            _ => None,
        })
        .unwrap();
    serde_json::json!({"focused":focused,"selected":selected,"panels":panels,"events":events})
}
async fn record(
    ui: &UiAutomation,
    steps: &mut Vec<serde_json::Value>,
    action: &str,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let mut value = reading(&ui.semantics_snapshot().await?);
    value["action"] = serde_json::json!(action);
    steps.push(value);
    Ok(())
}
pub fn configure<W: Widget + WidgetInit + 'static>(
    mut window: Window<W>,
) -> anyhow::Result<Window<W>> {
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let style = env("SHADCN_STYLE", "nova");
        let mode = env("SHADCN_MODE", "light");
        let orientation = env("SHADCN_ORIENTATION", "horizontal");
        let kind = env("SHADCN_KIND", "manual");
        let rtl = env("SHADCN_RTL", "0") == "1";
        let transactions = std::env::var_os("SHADCN_TRANSACTIONS").is_some();
        let focus_case = std::env::var("SHADCN_FOCUS_CASE").ok();
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-tabs").step(
                "actual source-equivalent input",
                move |ui| {
                    let (style, mode, orientation, kind) = (
                        style.clone(),
                        mode.clone(),
                        orientation.clone(),
                        kind.clone(),
                    );
                    let focus_case = focus_case.clone();
                    async move {
                        ui.wait_for_id("default-account").visible().await?;
                        ui.move_mouse((635.0, 515.0)).await?;
                        ui.wait_until_idle(Duration::from_secs(3)).await?;
                        ui.render_frame().await?;
                        let snapshot = ui.semantics_snapshot().await?;
                        let prefix = format!("artifacts/native-tabs-{style}-{mode}-{orientation}");
                        if let Some(kind) = &focus_case {
                            let mut steps = Vec::new();
                            record(&ui, &mut steps, "initial").await?;
                            ui.find_by_id("default-account").await?.focus().await?;
                            record(&ui, &mut steps, "focus-account").await?;
                            if kind != "all-disabled" {
                                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                                record(&ui, &mut steps, "next").await?;
                            }
                            if kind == "disabled-memory" {
                                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                                record(&ui, &mut steps, "next").await?;
                            }
                            if kind == "active-focus" {
                                ui.find_by_id("default-account").await?.focus().await?;
                                record(&ui, &mut steps, "focus-account").await?;
                            }
                            ui.press_key(Key::Named(NamedKey::Tab)).await?;
                            record(&ui, &mut steps, "leave").await?;
                            ui.set_modifiers(ModifiersState::SHIFT).await?;
                            ui.press_key(Key::Named(NamedKey::Tab)).await?;
                            ui.set_modifiers(ModifiersState::empty()).await?;
                            record(&ui, &mut steps, "return").await?;
                            std::fs::write(format!("artifacts/native-tabs-{kind}-focus.json"),
                                serde_json::to_string_pretty(&serde_json::json!({"kind":kind,"steps":steps}))?)?;
                            return Ok(());
                        }
                        if !transactions {
                            std::fs::write(
                                format!("{prefix}.json"),
                                serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                            )?;
                            ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                            ui.find_by_id("default-account").await?.focus().await?;
                            let mut keyboard = Vec::new();
                            for target in [
                                "default-panel-account",
                                "default-action-account",
                                "line-account",
                            ] {
                                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                                ui.wait_for_id(target).focused(true).await?;
                                keyboard.push(target);
                            }
                            std::fs::write(
                                format!("{prefix}-keyboard.json"),
                                serde_json::to_string_pretty(&keyboard)?,
                            )?;
                        }
                        if transactions {
                            let mut steps = Vec::new();
                            let mut initial = reading(&snapshot);
                            initial["action"] = serde_json::json!("initial");
                            steps.push(initial);
                            ui.press_key(Key::Named(NamedKey::Tab)).await?;
                            ui.wait_until_idle(Duration::from_secs(3)).await?;
                            let entry = reading(&ui.semantics_snapshot().await?)["focused"].clone();
                            ui.find_by_id("default-account").await?.focus().await?;
                            for (name, key) in [
                                (
                                    if rtl { "ArrowLeft" } else { "ArrowRight" },
                                    if rtl {
                                        NamedKey::ArrowLeft
                                    } else {
                                        NamedKey::ArrowRight
                                    },
                                ),
                                (
                                    if rtl { "ArrowLeft" } else { "ArrowRight" },
                                    if rtl {
                                        NamedKey::ArrowLeft
                                    } else {
                                        NamedKey::ArrowRight
                                    },
                                ),
                                ("End", NamedKey::End),
                                ("Enter", NamedKey::Enter),
                                ("Home", NamedKey::Home),
                                ("Space", NamedKey::Space),
                            ] {
                                ui.press_key(Key::Named(key)).await?;
                                ui.wait_until_idle(Duration::from_secs(3)).await?;
                                let mut value = reading(&ui.semantics_snapshot().await?);
                                value["action"] = serde_json::json!(name);
                                steps.push(value);
                            }
                            for name in ["disable", "remove"] {
                                ui.find_by_id(name).await?.click().await?;
                                ui.wait_until_idle(Duration::from_secs(3)).await?;
                                let mut value = reading(&ui.semantics_snapshot().await?);
                                value["action"] = serde_json::json!(name);
                                steps.push(value);
                            }
                            std::fs::write(
                                format!(
                                    "artifacts/native-tabs-{kind}-{}-transactions.json",
                                    if rtl { "rtl" } else { "ltr" }
                                ),
                                serde_json::to_string_pretty(
                                    &serde_json::json!({"kind":kind,"rtl":rtl,"entry":entry,"steps":steps}),
                                )?,
                            )?;
                        }
                        Ok(())
                    }
                },
            ),
        );
    }
    Ok(window)
}
