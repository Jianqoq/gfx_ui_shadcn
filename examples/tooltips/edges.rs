//! Focus/hover ownership and non-hoverable popup input, from an independent browser oracle.
use gfx_ui_shadcn::gfx_ui::{automation::AutomationScenario, lib::tokio::time::sleep};
use std::time::Duration;
pub fn scenario(name: String) -> AutomationScenario {
    AutomationScenario::new("native-tooltip-edges").step(
        "official focus and pointer policy",
        move |ui| {
            let name = name.clone();
            async move {
                let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
                    "../../tests/fixtures/tooltip-input-edges.json"
                ))?;
                let source = cases
                    .iter()
                    .find(|c| c["name"] == name)
                    .ok_or_else(|| anyhow::anyhow!("missing source Tooltip edge"))?;
                ui.wait_for_id("a-trigger").visible().await?;
                ui.move_mouse((630.0, 830.0)).await?;
                let mut readings = Vec::new();
                for step in source["steps"].as_array().unwrap() {
                    let action = step["action"].as_str().unwrap();
                    match action {
                        "initial" => {}
                        "focus-a" => ui.find_by_id("a-trigger").await?.focus().await?,
                        "control-open" | "control-close" => {
                            ui.find_by_id("control").await?.click().await?
                        }
                        "wait-closed-a" => {
                            ui.wait_for_id("phase-a").value("closed").await?;
                        }
                        "hover-a" => ui.move_mouse((190.0, 160.0)).await?,
                        "wait-open-a" => {
                            ui.wait_for_id("phase-a").value("open").await?;
                        }
                        "leave" => ui.move_mouse((630.0, 830.0)).await?,
                        "popup" => {
                            let snapshot = ui.semantics_snapshot().await?;
                            let b = snapshot
                                .unique_node_by_automation_id("a-popup")
                                .unwrap()
                                .bounds;
                            ui.move_mouse((b.x + b.width / 2.0, b.y + b.height / 2.0))
                                .await?;
                        }
                        "wait-40" => sleep(Duration::from_millis(40)).await,
                        "wait-260" => sleep(Duration::from_millis(260)).await,
                        _ => anyhow::bail!("unknown Tooltip edge action {action}"),
                    }
                    for _ in 0..2 {
                        ui.render_frame().await?;
                    }
                    readings.push(super::reading(action, &ui.semantics_snapshot().await?)?);
                }
                std::fs::write(
                    format!("artifacts/native-tooltip-edge-{name}.json"),
                    serde_json::to_string_pretty(&readings)?,
                )?;
                for (a, b) in readings.iter().zip(source["steps"].as_array().unwrap()) {
                    anyhow::ensure!(
                        a == b,
                        "Tooltip edge {}: actual={} expected={}",
                        a["action"],
                        a,
                        b
                    );
                }
                Ok(())
            }
        },
    )
}
