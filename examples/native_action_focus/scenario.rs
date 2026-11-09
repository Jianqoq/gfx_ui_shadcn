use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
};
use std::time::Duration;
async fn record(
    ui: &UiAutomation,
    phase: &str,
    states: &mut Vec<serde_json::Value>,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let n = ui.find_by_id("trigger").await?.snapshot().await?;
    states.push(serde_json::json!({"phase":phase,"focused":n.focused,
        "box":{"x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height}}));
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-action-focus-{style}-{mode}-{phase}.png"
    ))?;
    Ok(())
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    std::fs::create_dir_all("artifacts")?;
    ui.wait_for_id("trigger").visible().await?;
    ui.move_mouse((740., 560.)).await?;
    let mut states = Vec::new();
    record(&ui, "idle", &mut states).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    record(&ui, "keyboard", &mut states).await?;
    for (key, phase) in [
        (NamedKey::F9, "radius-0"),
        (NamedKey::F10, "radius-3"),
        (NamedKey::F11, "radius-20"),
    ] {
        ui.press_key(Key::Named(key)).await?;
        record(&ui, phase, &mut states).await?;
    }
    ui.press_key(Key::Named(NamedKey::F12)).await?;
    ui.find_by_id("trigger").await?.click().await?;
    ui.move_mouse((740., 560.)).await?;
    record(&ui, "same-owner-pointer", &mut states).await?;
    ui.find_by_id("outside").await?.click().await?;
    ui.find_by_id("trigger").await?.click().await?;
    ui.move_mouse((740., 560.)).await?;
    record(&ui, "pointer", &mut states).await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    record(&ui, "keyboard-again", &mut states).await?;
    ui.find_by_id("outside").await?.focus().await?;
    record(&ui, "blurred", &mut states).await?;
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/native-action-focus.json"
    ))?;
    let case = oracle
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["style"] == style && c["mode"] == mode)
        .unwrap();
    for (a, e) in states.iter().zip(case["states"].as_array().unwrap()) {
        assert_eq!(a["phase"], e["phase"]);
        assert_eq!(a["focused"], e["focused"]);
        for d in ["x", "y", "width", "height"] {
            assert!(
                (a["box"][d].as_f64().unwrap() - e["box"][d].as_f64().unwrap()).abs() < 0.04,
                "{} {d} differs from official geometry",
                a["phase"]
            );
        }
    }
    std::fs::write(
        format!("artifacts/native-action-focus-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"states":states}),
        )?,
    )?;
    Ok(())
}
pub fn acceptance() -> AutomationScenario {
    AutomationScenario::new("native-action-focus").step(
        "default action focus ownership and paint",
        move |ui| async move { run(ui).await },
    )
}
