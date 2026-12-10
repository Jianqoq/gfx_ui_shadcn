use gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot;
use serde_json::Value;

pub fn reference() -> Value {
    serde_json::from_str(include_str!(
        "../../tests/fixtures/item-direction-browser.json"
    ))
    .unwrap()
}

pub fn check_layout(snapshot: &AutomationSnapshot, expected: &Value) -> anyhow::Result<()> {
    let origin = snapshot
        .unique_node_by_automation_id("item")
        .unwrap()
        .bounds;
    let size: [f32; 2] = serde_json::from_value(expected["size"].clone())?;
    check_bounds(
        "item",
        &[origin.width, origin.height],
        &size,
        &expected["phase"],
    )?;
    for (name, target) in expected["parts"].as_object().unwrap() {
        let b = snapshot
            .unique_node_by_automation_id(name)
            .ok_or_else(|| anyhow::anyhow!("Missing Item part {name}"))?
            .bounds;
        let browser: [f32; 4] = serde_json::from_value(target.clone())?;
        check_bounds(
            name,
            &[b.x - origin.x, b.y - origin.y, b.width, b.height],
            &browser,
            &expected["phase"],
        )?;
    }
    Ok(())
}
fn check_bounds(name: &str, native: &[f32], browser: &[f32], phase: &Value) -> anyhow::Result<()> {
    anyhow::ensure!(
        native
            .iter()
            .zip(browser)
            .all(|(actual, expected)| (actual - expected).abs() < 0.07),
        "{phase} {name}: native {native:?}, Chromium {browser:?}"
    );
    Ok(())
}
