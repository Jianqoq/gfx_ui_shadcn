//! Actual native pointer and focus exercise for an ordinary wrapped Hover Card link.
use gfx_ui::{automation::AutomationScenario, lib::tokio::time::sleep};
use serde_json::Value;
use std::time::Duration;

pub const LABEL: &str = "the strategy library for historical backtest configurations";

fn case() -> String {
    super::env("SHADCN_INLINE_CASE", "hover-first")
}

pub fn top() -> f32 {
    if case() == "focus-flip" { 640.0 } else { 160.0 }
}

fn bounds(value: &Value) -> [f32; 4] {
    ["x", "y", "width", "height"].map(|field| value[field].as_f64().unwrap() as f32)
}

fn center(value: &Value) -> (f32, f32) {
    let [x, y, width, height] = bounds(value);
    (x + width / 2.0, y + height / 2.0)
}

pub fn scenario() -> AutomationScenario {
    AutomationScenario::new("native-hover-card-inline").step(
        "inline link placement",
        |ui| async move {
            let (style, mode, id) = (
                super::env("SHADCN_STYLE", "nova"),
                super::env("SHADCN_MODE", "light"),
                case(),
            );
            let cases: Vec<Value> = serde_json::from_str(include_str!(
                "../../tests/fixtures/hover-card-inline-browser.json"
            ))?;
            let expected = cases
                .iter()
                .find(|case| case["style"] == style && case["mode"] == mode && case["id"] == id)
                .ok_or_else(|| {
                    anyhow::anyhow!("missing browser inline case {style}/{mode}/{id}")
                })?;
            let lines = expected["lines"].as_array().unwrap();
            let first = center(lines.first().unwrap());
            let last = center(lines.last().unwrap());
            ui.wait_for_id("trigger").visible().await?;
            ui.move_mouse((950.0, 700.0)).await?;
            ui.find_by_id("outside").await?.focus().await?;
            match id.as_str() {
                "hover-first" => ui.move_mouse(first).await?,
                "hover-last" => ui.move_mouse(last).await?,
                "hover-move" => {
                    ui.move_mouse(first).await?;
                    sleep(Duration::from_millis(80)).await;
                    ui.move_mouse(last).await?;
                }
                "hover-focus" => {
                    ui.move_mouse(first).await?;
                    ui.move_mouse(last).await?;
                    ui.find_by_id("trigger").await?.focus().await?;
                }
                "focus-bottom" | "focus-flip" => {
                    // Still within the trigger's native layout box, outside the final text fragment.
                    ui.move_mouse((450.0, last.1)).await?;
                    sleep(Duration::from_millis(260)).await;
                    anyhow::ensure!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("content")
                            .is_none(),
                        "hovering a gap did not stay closed"
                    );
                    ui.find_by_id("trigger").await?.focus().await?;
                }
                _ => anyhow::bail!("unknown inline scenario {id}"),
            }
            ui.wait_for_id("phase").value("open").await?;
            for _ in 0..3 {
                ui.render_frame().await?;
            }
            let read = async || -> anyhow::Result<[f32; 4]> {
                let snapshot = ui.semantics_snapshot().await?;
                let popup = snapshot
                    .unique_node_by_automation_id("content")
                    .ok_or_else(|| anyhow::anyhow!("inline popup did not remain mounted"))?;
                let bounds = popup.bounds;
                Ok([bounds.x, bounds.y, bounds.width, bounds.height])
            };
            let actual = read().await?;
            for (actual, expected) in actual.into_iter().zip(bounds(&expected["placement"])) {
                // Browser translates its final box to rounded CSS pixels.
                anyhow::ensure!(
                    (actual - expected).abs() <= 1.0,
                    "{style}/{mode}/{id}: native {actual} CSS px, Chromium {expected} CSS px"
                );
            }
            if id == "hover-last" {
                // The first line remains an exposed trigger hit above the open card.
                ui.move_mouse(first).await?;
                for _ in 0..3 {
                    ui.render_frame().await?;
                }
                anyhow::ensure!(
                    actual == read().await?,
                    "an open card moved to a different line"
                );
            }
            println!("inline {style}/{mode}/{id}: {actual:?}");
            Ok(())
        },
    )
}
