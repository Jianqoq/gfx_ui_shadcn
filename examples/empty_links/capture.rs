use gfx_ui_shadcn::gfx_ui::{
    automation::{Screenshot, UiAutomation},
    input::{Key, NamedKey},
    semantics::AutomationBounds,
};
use std::time::Duration;

fn pixels(image: &Screenshot, bounds: AutomationBounds) -> impl Iterator<Item = [u8; 3]> + '_ {
    let scale = image.width() as f32 / 560.;
    let x0 = (bounds.x * scale).ceil() as usize;
    let x1 = ((bounds.x + bounds.width) * scale).floor() as usize;
    let y0 = (bounds.y * scale).floor() as usize;
    let y1 = ((bounds.y + bounds.height) * scale).ceil() as usize;
    (y0..y1).flat_map(move |y| {
        (x0..x1).map(move |x| {
            image.rgba8()[(y * image.width() as usize + x) * 4..][..3]
                .try_into()
                .unwrap()
        })
    })
}
fn bar(image: &Screenshot, bounds: AutomationBounds, background: u8) -> usize {
    let scale = image.width() as f32 / 560.;
    let x0 = (bounds.x * scale).ceil() as usize + 1;
    let x1 = ((bounds.x + bounds.width) * scale).floor() as usize - 1;
    let y0 = ((bounds.y + bounds.height * 0.75) * scale).floor() as usize;
    let y1 = ((bounds.y + bounds.height) * scale).ceil() as usize;
    (y0..y1)
        .map(|y| {
            let mut longest = 0;
            let mut current = 0;
            for x in x0..x1 {
                let pixel = &image.rgba8()[(y * image.width() as usize + x) * 4..][..3];
                if pixel.iter().any(|v| v.abs_diff(background) > 12) {
                    current += 1;
                    longest = longest.max(current);
                } else {
                    current = 0;
                }
            }
            longest
        })
        .max()
        .unwrap_or(0)
}
async fn frame(ui: &UiAutomation, artifact: &str, name: &str) -> anyhow::Result<Screenshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!("{artifact}-{name}.png"))?;
    Ok(image)
}
pub async fn run(ui: UiAutomation, component: &str) -> anyhow::Result<()> {
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned());
    let style = if super::style() == gfx_ui_shadcn::style::Style::Vega {
        "vega"
    } else {
        "nova"
    };
    let artifact = format!("artifacts/native-{component}-links-{style}-{mode}");
    ui.wait_for_id("direct").visible().await?;
    ui.move_mouse((520., 280.)).await?;
    let direct = ui.find_by_id("direct").await?;
    let nested = ui.find_by_id("nested").await?;
    let direct_initial = direct.snapshot().await?;
    let nested_initial = nested.snapshot().await?;
    let label = ui
        .find_by_id("direct-label")
        .await?
        .snapshot()
        .await?
        .bounds;
    let nested_label = ui
        .find_by_id("nested-label")
        .await?
        .snapshot()
        .await?
        .bounds;
    anyhow::ensure!(
        label.width > 4.
            && label.height > 0.
            && nested_label.width > 4.
            && nested_label.height > 0.,
        "native text labels have no measurable area"
    );
    let idle = frame(&ui, &artifact, "idle").await?;
    let background = if mode == "dark" { 10 } else { 255 };
    let direct_bar = bar(&idle, label, background);
    let nested_bar = bar(&idle, nested_label, background);
    let scale = idle.width() as f32 / 560.;
    anyhow::ensure!(
        direct_bar as f32 > label.width * scale * 0.75,
        "source underline missing: {direct_bar}, {label:?}"
    );
    anyhow::ensure!(
        (nested_bar as f32) < nested_label.width * scale * 0.5,
        "nested anchor incorrectly underlined: {nested_bar}, {nested_label:?}"
    );
    direct.hover().await?;
    let hovered = frame(&ui, &artifact, "hover").await?;
    let blue = pixels(&hovered, label)
        .filter(|[r, g, b]| *b > r.saturating_add(20) && *b > g.saturating_add(10))
        .count();
    anyhow::ensure!(blue >= 3, "direct hover did not paint primary: {blue}");
    nested.hover().await?;
    let nested_hover = frame(&ui, &artifact, "nested").await?;
    let nested_blue = pixels(&nested_hover, nested_label)
        .filter(|[r, g, b]| *b > r.saturating_add(20) && *b > g.saturating_add(10))
        .count();
    anyhow::ensure!(
        nested_blue == 0,
        "nested hover inherited the direct-only color"
    );
    direct.hover().await?;
    ui.invoke_command(format!("{component}-links.recolor"))
        .await?;
    let recolored = frame(&ui, &artifact, "recolor").await?;
    let green = pixels(&recolored, label)
        .filter(|[r, g, b]| *g > r.saturating_add(20) && *g > b.saturating_add(10))
        .count();
    anyhow::ensure!(green >= 3, "live primary not painted: {green}");
    direct.click().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let status = ui.find_by_id("status").await?;
    anyhow::ensure!(
        status.snapshot().await?.name.as_deref() == Some("#direct · 1"),
        "native pointer activation was lost"
    );
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    anyhow::ensure!(
        status.snapshot().await?.name.as_deref() == Some("#direct · 1"),
        "Space activated a link"
    );
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    anyhow::ensure!(
        status.snapshot().await?.name.as_deref() == Some("#direct · 2"),
        "Enter did not activate the link"
    );
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("nested").focused(true).await?;
    let final_direct = direct.snapshot().await?;
    let final_nested = nested.snapshot().await?;
    anyhow::ensure!(
        final_direct.id == direct_initial.id
            && final_direct.bounds == direct_initial.bounds
            && final_nested.id == nested_initial.id
            && final_nested.bounds == nested_initial.bounds,
        "paint-only changes replaced or moved links"
    );
    std::fs::write(
        format!("{artifact}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style": style, "mode": mode, "direct_underline_run": direct_bar, "nested_underline_run": nested_bar,
            "blue_pixels": blue, "nested_blue_pixels": nested_blue, "green_pixels": green,
            "stable_owner_and_geometry": true, "pointer_activation": true, "enter_activation": true, "space_ignored": true, "tab_order": true
        }))?,
    )?;
    Ok(())
}
