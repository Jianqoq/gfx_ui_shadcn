use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    semantics::AutomationBounds,
};
use std::time::Duration;
fn boxed(b: AutomationBounds) -> serde_json::Value {
    serde_json::json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn record(ui: &UiAutomation, phase: &str) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let trigger = snapshot
        .unique_node_by_automation_id("trigger")
        .ok_or_else(|| anyhow::anyhow!("trigger missing"))?;
    let popup = snapshot
        .unique_node_by_automation_id("popup")
        .ok_or_else(|| anyhow::anyhow!("popup missing"))?;
    Ok(
        serde_json::json!({"phase":phase,"trigger":boxed(trigger.bounds),"popup":boxed(popup.bounds)}),
    )
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let axis = std::env::var("SHADCN_AXIS").unwrap_or_else(|_| "none".into());
    ui.wait_for_id("trigger").visible().await?;
    ui.move_mouse((180., 205.)).await?;
    ui.wait_for_id("popup").visible().await?;
    let first = ui.find_by_id("popup").await?.snapshot().await?.id;
    let mut states = vec![record(&ui, "entered").await?];
    ui.move_mouse((290., 220.)).await?;
    states.push(record(&ui, "moved").await?);
    ui.press_key(Key::Named(NamedKey::F6)).await?;
    states.push(record(&ui, "layout-shift").await?);
    ui.press_key(Key::Named(NamedKey::F7)).await?;
    states.push(record(&ui, "tracking-off").await?);
    ui.press_key(Key::Named(NamedKey::F8)).await?;
    ui.move_mouse((310., 240.)).await?;
    states.push(record(&ui, "tracking-restored").await?);
    assert_eq!(ui.find_by_id("popup").await?.snapshot().await?.id, first);
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.move_mouse((740., 560.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.find_by_id("trigger").await?.focus().await?;
    ui.wait_for_id("popup").visible().await?;
    states.push(record(&ui, "keyboard").await?);
    ui.move_mouse((220., 230.)).await?;
    states.push(record(&ui, "keyboard-hover").await?);
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/fixtures/tooltip-cursor.json"))?;
    let source = expected
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["axis"] == axis && c["style"] == style && c["mode"] == mode)
        .unwrap();
    for (actual, expected) in states.iter().zip(source["states"].as_array().unwrap()) {
        assert_eq!(actual["phase"], expected["phase"]);
        for element in ["trigger", "popup"] {
            for dimension in ["x", "y", "width", "height"] {
                let a = actual[element][dimension].as_f64().unwrap();
                let e = expected[element][dimension].as_f64().unwrap();
                anyhow::ensure!(
                    (a - e).abs() < 0.04,
                    "{axis}/{} {element}/{dimension}: {a} != {e}",
                    actual["phase"]
                );
            }
        }
    }
    std::fs::create_dir_all("artifacts")?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-tooltip-cursor-{style}-{mode}-{axis}.png"
    ))?;
    std::fs::write(
        format!("artifacts/native-tooltip-cursor-{style}-{mode}-{axis}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"axis":axis,"states":states}),
        )?,
    )?;
    Ok(())
}
pub fn acceptance() -> AutomationScenario {
    AutomationScenario::new("native-tooltip-cursor").step(
        "source cursor axes and retained input",
        move |ui| async move { run(ui).await },
    )
}
