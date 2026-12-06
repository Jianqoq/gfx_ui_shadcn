use gfx_ui_shadcn::gfx_ui::automation::UiAutomation;
use serde_json::{Value, json};
use std::time::Duration;

const PANEL: &str = "light-default-panel";

async fn check(ui: &UiAutomation, phase: &str, expected: &Value) -> anyhow::Result<f32> {
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let node = ui.find_by_id(PANEL).await?.snapshot().await?;
    let browser = expected[phase]["displayed"].as_f64().unwrap() as f32;
    anyhow::ensure!(
        (node.bounds.width - browser).abs() < 0.03,
        "{phase}: native width {}, browser {browser}",
        node.bounds.width
    );
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-collapsible-width-{phase}.png"))?;
    Ok(node.bounds.width)
}

pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let expected: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/collapsible-width-browser.json"
    ))?;
    let trigger = ui.find_by_id("light-default-trigger").await?;
    trigger.click().await?;
    ui.wait_for_id("width-body").visible().await?;
    ui.invoke_command("collapsible.midpoint").await?;
    let opening = check(&ui, "opening", &expected).await?;
    ui.invoke_command("collapsible.finish").await?;
    let open = check(&ui, "open", &expected).await?;
    ui.invoke_command("collapsible.resize").await?;
    let resized = check(&ui, "resized", &expected).await?;
    trigger.click().await?;
    ui.invoke_command("collapsible.midpoint").await?;
    let closing = check(&ui, "closing", &expected).await?;
    ui.invoke_command("collapsible.finish").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    anyhow::ensure!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id(PANEL)
            .is_none()
    );
    println!(
        "Native Collapsible width {}",
        json!({ "opening": opening, "open": open, "resized": resized, "closing": closing })
    );
    Ok(())
}
