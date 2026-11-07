use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::json;
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    let initial = ui.semantics_snapshot().await?;
    let card_id = initial.unique_node_by_automation_id("card").unwrap().id;
    let mut phases = Vec::new();
    for (phase, action, expected) in [
        ("initial", None, "center"),
        ("left", Some("left"), "left"),
        ("right", Some("right"), "right"),
        ("center", Some("center"), "center"),
        ("default_rtl", Some("clear"), "right"),
        ("default_ltr", Some("ltr"), "left"),
    ] {
        if let Some(action) = action {
            ui.find_by_id(action).await?.click().await?;
        }
        ui.move_mouse((460., 360.)).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        anyhow::ensure!(snapshot.unique_node_by_automation_id("card").unwrap().id == card_id);
        let Some(AutomationValue::Text(metrics)) = &snapshot
            .unique_node_by_automation_id("metrics")
            .unwrap()
            .value
        else {
            anyhow::bail!("Missing actual prepared native text metrics");
        };
        let mut rows: Vec<serde_json::Value> = serde_json::from_str(metrics)?;
        anyhow::ensure!(rows.len() == 4);
        for row in &mut rows {
            let id = format!("{}-text", row["part"].as_str().unwrap());
            let b = snapshot.unique_node_by_automation_id(&id).unwrap().bounds;
            row["box"] = json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
            anyhow::ensure!(row["align"] == expected, "Wrong prepared alignment: {row}");
        }
        let boxes: Vec<_> = snapshot
            .nodes
            .iter()
            .filter_map(|node| {
                let id = node.automation_id.as_deref()?;
                if ![
                    "card",
                    "header",
                    "title",
                    "description",
                    "content",
                    "footer",
                ]
                .contains(&id)
                {
                    return None;
                }
                let b = node.bounds;
                Some(json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}))
            })
            .collect();
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-card-alignment-{style}-{mode}-{phase}.png"
        ))?;
        phases.push(json!({"phase":phase,"rows":rows,"boxes":boxes}));
    }
    std::fs::write(
        format!("artifacts/native-card-alignment-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"phases":phases,"capture_completed":true}),
        )?,
    )?;
    println!("Native retained Card alignment verified for {style}/{mode}.");
    Ok(())
}
