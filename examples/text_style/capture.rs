use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::json;
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    let original = ui.semantics_snapshot().await?;
    let retained: Vec<_> = ["card", "title", "label", "title-text", "label-text"]
        .into_iter()
        .map(|id| (id, original.unique_node_by_automation_id(id).unwrap().id))
        .collect();
    let mut phases = Vec::new();
    for (phase, action, custom) in [
        ("initial", None, false),
        ("styled", Some("apply"), true),
        ("reset", Some("reset"), false),
        ("restyled", Some("apply"), true),
        ("palette", Some("palette"), true),
        ("palette_reset", Some("reset"), false),
    ] {
        if let Some(action) = action {
            ui.find_by_id(action).await?.click().await?;
        }
        ui.move_mouse((460., 280.)).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        for (id, node) in &retained {
            anyhow::ensure!(snapshot.unique_node_by_automation_id(id).unwrap().id == *node);
        }
        let Some(AutomationValue::Text(metrics)) = &snapshot
            .unique_node_by_automation_id("metrics")
            .unwrap()
            .value
        else {
            anyhow::bail!("Missing actual prepared Text attributes");
        };
        let mut rows: Vec<serde_json::Value> = serde_json::from_str(metrics)?;
        anyhow::ensure!(rows.len() == 2);
        for row in &mut rows {
            let title = row["part"] == "title";
            anyhow::ensure!(row["family"] == if custom { "serif" } else { "Inter" });
            anyhow::ensure!(row["weight"] == if custom { 700 } else { 500 });
            anyhow::ensure!(row["font_size"] == if title { 16. } else { 14. });
            anyhow::ensure!(
                row["line_height"]
                    == if title {
                        if style == "nova" { 22. } else { 24. }
                    } else {
                        14.
                    }
            );
            let b = snapshot
                .unique_node_by_automation_id(&format!("{}-text", row["part"].as_str().unwrap()))
                .unwrap()
                .bounds;
            row["box"] = json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
        }
        let boxes: Vec<_> = ["card", "header", "title", "description", "content", "label"]
            .into_iter()
            .map(|id| {
                let b = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}})
            })
            .collect();
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-text-style-{style}-{mode}-{phase}.png"
        ))?;
        phases.push(json!({"phase":phase,"rows":rows,"boxes":boxes}));
    }
    std::fs::write(
        format!("artifacts/native-text-style-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"phases":phases,"capture_completed":true}),
        )?,
    )?;
    println!("Native authored root text states verified for {style}/{mode}.");
    Ok(())
}
