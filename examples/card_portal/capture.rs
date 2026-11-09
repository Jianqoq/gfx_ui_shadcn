use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::json;
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let initial = ui.semantics_snapshot().await?;
    let identities = ["card", "header", "portal", "inner-card"]
        .map(|id| (id, initial.unique_node_by_automation_id(id).unwrap().id));
    let mut states = Vec::new();
    for phase in ["default", "small", "spacing"] {
        if phase != "default" {
            ui.find_by_id(phase).await?.click().await?;
        }
        ui.move_mouse((890., 590.)).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        for (id, identity) in identities {
            anyhow::ensure!(
                snapshot.unique_node_by_automation_id(id).unwrap().id == identity,
                "Card state change replaced {id}"
            );
        }
        let Some(AutomationValue::Text(value)) = &snapshot
            .unique_node_by_automation_id("metrics")
            .unwrap()
            .value
        else {
            anyhow::bail!("Missing prepared Card metrics");
        };
        let metrics: serde_json::Value = serde_json::from_str(value)?;
        anyhow::ensure!(metrics["footer_spacing"] == 0.);
        anyhow::ensure!(metrics["title_font_size"] == 16.);
        anyhow::ensure!(metrics["inner_title_font_size"] == 16.);
        let mut rows = serde_json::Map::new();
        for id in [
            "card",
            "header",
            "title",
            "content",
            "portal",
            "floating-title",
            "floating-description",
            "floating-action",
            "floating-footer",
            "inner-card",
            "inner-header",
            "inner-title",
            "inner-footer",
        ] {
            let b = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
            rows.insert(
                id.to_owned(),
                json!({"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}),
            );
        }
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-card-portal-{style}-{mode}-{phase}.png"
        ))?;
        states.push(json!({"phase":phase,"rows":rows,"metrics":metrics}));
    }
    let output = json!({"style":style,"mode":mode,"states":states,"retained_identity":true,"capture_completed":true});
    std::fs::write(
        format!("artifacts/native-card-portal-{style}-{mode}.json"),
        serde_json::to_string_pretty(&output)? + "\n",
    )?;
    println!("Verified physical Card Portal for {style}/{mode}.");
    Ok(())
}
