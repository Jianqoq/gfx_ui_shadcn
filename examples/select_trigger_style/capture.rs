use super::super::*;
use gfx_ui::{automation::Screenshot, input::MouseButton, semantics::AutomationBounds};
use std::time::Duration;
fn pixel(frame: &Screenshot, x: f32, y: f32) -> [u8; 3] {
    let scale = frame.width() as f32 / 400.;
    let (x, y) = ((x * scale).floor() as usize, (y * scale).floor() as usize);
    frame.rgba8()[(y * frame.width() as usize + x) * 4..][..3]
        .try_into()
        .unwrap()
}
async fn frame(
    ui: &UiAutomation,
    mode: &str,
    name: &str,
    b: AutomationBounds,
) -> anyhow::Result<([u8; 3], [u8; 3])> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!("artifacts/native-select-style-{mode}-{name}.png"))?;
    Ok((
        pixel(&image, b.x + b.width * 0.5, b.y + 4.),
        pixel(&image, b.x + 0.5, b.y + b.height * 0.5),
    ))
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let dark = mode == "dark";
    ui.wait_for_id("custom").visible().await?;
    let base = ui.find_by_id("default").await?;
    let custom = ui.find_by_id("custom").await?;
    let bounds = custom.snapshot().await?.bounds;
    let owner = custom.snapshot().await?.id;
    ui.move_mouse((360., 200.)).await?;
    let idle = frame(&ui, &mode, "idle", bounds).await?;
    anyhow::ensure!(
        idle.0 == if dark { [37, 40, 43] } else { [255, 255, 255] },
        "idle background: {idle:?}"
    );
    anyhow::ensure!(idle.1 == [80, 90, 100], "custom border: {idle:?}");
    base.hover().await?;
    let default = frame(&ui, &mode, "default-hover", base.snapshot().await?.bounds).await?;
    anyhow::ensure!(
        default.0 == if dark { [55, 60, 65] } else { [255, 255, 255] },
        "default recipe changed: {default:?}"
    );
    custom.hover().await?;
    let hovered = frame(&ui, &mode, "custom-hover", bounds).await?;
    anyhow::ensure!(
        hovered.0 == [25, 99, 235],
        "hover output not painted: {hovered:?}"
    );
    ui.invoke_command("select.recolor").await?;
    let live = frame(&ui, &mode, "live-tokens", bounds).await?;
    anyhow::ensure!(live.0 == [0, 142, 88], "live tokens not painted: {live:?}");
    ui.invoke_command("select.border").await?;
    let extra = frame(&ui, &mode, "extra-dependency", bounds).await?;
    anyhow::ensure!(
        extra.1 == [200, 120, 0],
        "declared dependency not painted: {extra:?}"
    );
    custom.focus().await?;
    let focused = frame(&ui, &mode, "focus", bounds).await?;
    anyhow::ensure!(
        focused.1 == [0, 80, 200],
        "focus priority lost: {focused:?}"
    );
    ui.find_by_id("page").await?.focus().await?;
    ui.invoke_command("select.invalid").await?;
    let invalid = frame(&ui, &mode, "invalid", bounds).await?;
    anyhow::ensure!(
        if dark {
            invalid.1[0] > invalid.1[1] + 80 && invalid.1[0] > invalid.1[2] + 80
        } else {
            invalid.1 == [220, 0, 0]
        },
        "invalid priority lost: {invalid:?}"
    );
    ui.invoke_command("select.invalid").await?;
    ui.invoke_command("select.readonly").await?;
    ui.click(bounds.center().unwrap(), MouseButton::Left)
        .await?;
    let readonly = custom.snapshot().await?;
    anyhow::ensure!(
        readonly.read_only == Some(true) && !readonly.expanded.unwrap_or(false),
        "readonly styling changed interaction"
    );
    ui.invoke_command("select.disable").await?;
    ui.click(bounds.center().unwrap(), MouseButton::Left)
        .await?;
    let disabled = custom.snapshot().await?;
    anyhow::ensure!(
        disabled.disabled && !disabled.expanded.unwrap_or(false),
        "disabled styling changed interaction"
    );
    frame(&ui, &mode, "disabled", bounds).await?;
    anyhow::ensure!(
        disabled.id == owner && disabled.bounds == bounds,
        "colors changed owner or geometry"
    );
    println!(
        "SelectTriggerStyle {mode}: native default/custom/live-token/dependency/focus/invalid pixels and readonly/disabled identity passed"
    );
    Ok(())
}
