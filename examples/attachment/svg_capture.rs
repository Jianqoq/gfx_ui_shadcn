//! Actual-window checks for the caller-owned media SVGs and reactive currentColor.
use super::fixture::MediaComposition;
use gfx_ui_shadcn::{
    gfx_ui::automation::UiAutomation,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::json;
use std::{path::Path, time::Duration};

pub async fn run(ui: UiAutomation, composition: MediaComposition) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    let tokens = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    )
    .tokens
    .get_val();
    let folder = Path::new("artifacts/attachment-media-svg");
    std::fs::create_dir_all(folder)?;
    let prefix = format!("{style}-{mode}-{composition:?}").to_lowercase();
    ui.wait_for_id("h-default-svg").visible().await?;
    let mut baseline = Vec::new();
    let mut rows = Vec::new();
    for (phase, color) in [
        ("done", tokens.foreground),
        ("error", tokens.destructive),
        ("restored", tokens.foreground),
    ] {
        let command = if phase == "restored" { "done" } else { phase };
        ui.invoke_command(format!("attachment.{command}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let image = ui.screenshot_full().await?;
        let scale = image.width() as f32 / 900.;
        let expected_color = [color.r, color.g, color.b];
        for (index, (name, default_size)) in [
            ("h-default", 16.),
            ("h-sm", 16.),
            ("h-xs", 14.),
            ("v-default", 24.),
            ("v-sm", 24.),
            ("v-xs", 14.),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("{name}-svg");
            let svg = snapshot
                .unique_node_by_automation_id(&id)
                .ok_or_else(|| anyhow::anyhow!("Missing {name} SVG"))?;
            let b = svg.bounds;
            let expected = match composition {
                MediaComposition::Authored => (if name.ends_with("xs") { 28. } else { 29. }, 21.),
                _ => (default_size, default_size),
            };
            anyhow::ensure!(
                (b.width, b.height) == expected,
                "{phase} {name} SVG dimensions: expected {expected:?}, got {b:?}",
            );
            if phase == "done" {
                baseline.push((svg.id, b));
            } else {
                anyhow::ensure!(
                    (svg.id, b) == baseline[index],
                    "{name} SVG moved or remounted"
                );
            }
            let x = ((b.x + b.width / 2.) * scale) as usize;
            let y = ((b.y + b.height / 2.) * scale) as usize;
            let offset = (y * image.width() as usize + x) * 4;
            let actual = &image.rgba8()[offset..offset + 3];
            anyhow::ensure!(
                actual
                    .iter()
                    .zip(expected_color)
                    .all(|(a, b)| a.abs_diff(b) <= 2),
                "{phase} {name}: expected SVG color {expected_color:?}, got {actual:?}",
            );
            rows.push(json!({ "case": name, "phase": phase, "size": expected, "pixel": actual }));
        }
        image.save(folder.join(format!("{prefix}-{phase}.png")))?;
    }
    std::fs::write(
        folder.join(format!("{prefix}.json")),
        serde_json::to_string_pretty(&rows)?,
    )?;
    println!(
        "{prefix}: {} geometry and currentColor checks passed",
        rows.len()
    );
    Ok(())
}
