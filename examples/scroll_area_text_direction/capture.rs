//! Real native controls and observed fragments, with no copied browser measurements.
use super::*;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let status = snapshot
        .nodes
        .iter()
        .find(|n| n.automation_id.as_deref() == Some("status"))
        .ok_or_else(|| anyhow::anyhow!("Missing status"))?;
    let Some(AutomationValue::Text(text)) = &status.value else {
        anyhow::bail!("Missing status value")
    };
    let report: Value = serde_json::from_str(text)?;
    anyhow::ensure!(
        report.get("fragments").is_some(),
        "Text geometry has not committed"
    );
    Ok(report)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, case) = choice();
    let scene = format!("text-direction-{case}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    ui.wait_for_id("area").visible().await?;
    let mut phases = Vec::new();
    for op in [
        "initial",
        "move",
        "context-flip",
        "resize",
        "css-flip",
        "move-flipped",
        "context-reset",
    ] {
        let id = match op {
            "move" | "move-flipped" => Some("move"),
            "context-flip" | "context-reset" => Some("context"),
            "resize" => Some("resize"),
            "css-flip" => Some("css"),
            _ => None,
        };
        if let Some(id) = id {
            ui.find_by_id(id).await?.click().await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.find_by_id("read").await?.click().await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"scene":scene,"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/scroll-area-text-direction-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
