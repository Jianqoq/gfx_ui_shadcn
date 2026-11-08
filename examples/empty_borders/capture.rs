use gfx_ui_shadcn::gfx_ui::{
    automation::{Screenshot, UiAutomation},
    semantics::AutomationBounds,
};
use std::time::Duration;

fn stripe(
    image: &Screenshot,
    bounds: AutomationBounds,
    offset: f32,
    expected: [u8; 3],
    background: u8,
) -> (usize, usize, usize) {
    let scale = image.width() as f32 / 448.;
    let left = ((bounds.x + 24.) * scale).ceil() as usize;
    let right = ((bounds.x + bounds.width - 24.) * scale).floor() as usize;
    let y = ((bounds.y + offset) * scale).floor() as usize;
    let mut ink = 0;
    let mut gap = 0;
    for x in left..right {
        let pixel = &image.rgba8()[(y * image.width() as usize + x) * 4..][..3];
        if pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 3) {
            ink += 1;
        }
        if pixel.iter().all(|v| v.abs_diff(background) <= 3) {
            gap += 1;
        }
    }
    (ink, gap, right - left)
}
fn dashed(value: (usize, usize, usize), name: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        value.0 > value.2 / 5 && value.1 > value.2 / 10,
        "{name}: expected visible dashes and gaps: {value:?}"
    );
    Ok(())
}
async fn frame(ui: &UiAutomation, name: &str, phase: &str) -> anyhow::Result<Screenshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let shot = ui.screenshot_full().await?;
    shot.save(format!("artifacts/native-empty-borders-{name}-{phase}.png"))?;
    Ok(shot)
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".to_owned());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned());
    let name = format!("{style}-{mode}");
    ui.wait_for_id("dashed").visible().await?;
    let zero = ui.find_by_id("zero").await?;
    let dash = ui.find_by_id("dashed").await?;
    let solid = ui.find_by_id("solid").await?;
    let mixed = ui.find_by_id("mixed").await?;
    let before = [
        zero.snapshot().await?,
        dash.snapshot().await?,
        solid.snapshot().await?,
        mixed.snapshot().await?,
    ];
    let background = if mode == "dark" { 10 } else { 255 };
    let idle = frame(&ui, &name, "idle").await?;
    let no_border = stripe(&idle, before[0].bounds, 0.5, [80, 110, 140], background);
    anyhow::ensure!(
        no_border.0 == 0 && no_border.1 == no_border.2,
        "default recipe invented an outline"
    );
    let standard = stripe(&idle, before[1].bounds, 0.5, [80, 110, 140], background);
    dashed(standard, "default width")?;
    let custom = stripe(&idle, before[2].bounds, 0.5, [190, 90, 40], background);
    anyhow::ensure!(
        custom.0 > custom.2 * 9 / 10 && custom.1 == 0,
        "caller solid override lost: {custom:?}"
    );
    let asymmetric = stripe(&idle, before[3].bounds, 1.5, [80, 110, 140], background);
    dashed(asymmetric, "nonuniform widths")?;
    ui.invoke_command("empty-borders.recolor").await?;
    let recolored = frame(&ui, &name, "token").await?;
    let live = stripe(
        &recolored,
        before[1].bounds,
        0.5,
        [40, 150, 100],
        background,
    );
    dashed(live, "live token")?;
    let override_after = stripe(&recolored, before[2].bounds, 0.5, [190, 90, 40], background);
    anyhow::ensure!(
        override_after == custom,
        "theme overwrote caller border color"
    );
    ui.invoke_command("empty-borders.width").await?;
    let visible = frame(&ui, &name, "width").await?;
    let added = stripe(&visible, before[0].bounds, 0.5, [40, 150, 100], background);
    dashed(added, "late caller width")?;
    let after = [
        zero.snapshot().await?,
        dash.snapshot().await?,
        solid.snapshot().await?,
        mixed.snapshot().await?,
    ];
    for (a, b) in before.iter().zip(after.iter()) {
        anyhow::ensure!(
            a.id == b.id && a.bounds == b.bounds,
            "border changes recreated or moved an owner"
        );
    }
    std::fs::write(
        format!("artifacts/native-empty-borders-{name}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style": style, "mode": mode, "zero_width": no_border, "default": standard,
            "custom": custom, "asymmetric": asymmetric, "live_token": live, "late_width": added,
            "caller_color_preserved": true, "owner_and_geometry_stable": true
        }))?,
    )?;
    Ok(())
}
