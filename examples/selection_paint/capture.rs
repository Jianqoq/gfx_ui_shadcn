use gfx_ui_shadcn::gfx_ui::automation::UiAutomation;
use serde_json::json;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, case, _) = super::scene::parameters();
    let id = case["id"].as_str().unwrap();
    ui.wait_for_id("text").visible().await?;
    // A focused editor intentionally repeats its caret animation; capture after a frame, not idle.
    ui.render_frame().await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/selection-paint/native-{style}-{mode}-{id}-none.png"
    ))?;
    if case["kind"] != "card" {
        ui.find_by_id("control").await?.focus().await?;
    }
    ui.invoke_command("selection.paint").await?;
    // A focused editor intentionally repeats its caret animation; capture after a frame, not idle.
    ui.render_frame().await?;
    let box_ = ui.find_by_id("text").await?.snapshot().await?.bounds;
    ui.screenshot_full().await?.save(format!(
        "artifacts/selection-paint/native-{style}-{mode}-{id}.png"
    ))?;
    let rects = super::scene::READING
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .rects
        .clone();
    std::fs::write(
        format!("artifacts/selection-paint/native-{style}-{mode}-{id}.json"),
        serde_json::to_vec_pretty(
            &json!({"style":style,"mode":mode,"id":id,"box":[box_.x,box_.y,box_.width,box_.height],"selectionRects":rects}),
        )?,
    )?;
    Ok(())
}
