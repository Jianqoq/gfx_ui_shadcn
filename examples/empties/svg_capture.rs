//! Fresh native raster checks for automatically styled Empty SVGs.
use gfx_ui_shadcn::{
    gfx_ui::{automation::Screenshot, semantics::AutomationSnapshot},
    style::Style,
    theme::{Mode, Theme},
};

pub fn verify(
    image: &Screenshot,
    snapshot: &AutomationSnapshot,
    style: Style,
) -> anyhow::Result<Vec<serde_json::Value>> {
    let scale = image.width() as f32 / 1040.;
    let mut rows = Vec::new();
    for (name, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let bounds = snapshot
            .unique_node_by_automation_id(&format!("{name}-icon-image"))
            .ok_or_else(|| anyhow::anyhow!("missing unique {name} SVG"))?
            .bounds;
        let size = if style == Style::Nova { 16. } else { 24. };
        anyhow::ensure!(
            (bounds.width - size).abs() < 0.01 && (bounds.height - size).abs() < 0.01,
            "automatic SVG dimensions differ: {bounds:?}"
        );
        let color = Theme::new(mode, style).tokens.get_val().foreground;
        let expected = [color.r, color.g, color.b];
        let x0 = (bounds.x * scale).floor() as usize;
        let y0 = (bounds.y * scale).floor() as usize;
        let x1 = ((bounds.x + bounds.width) * scale).ceil() as usize;
        let y1 = ((bounds.y + bounds.height) * scale).ceil() as usize;
        anyhow::ensure!(
            x1 <= image.width() as usize && y1 <= image.height() as usize,
            "SVG is clipped outside the captured frame"
        );
        let mut ink = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let start = (y * image.width() as usize + x) * 4;
                if image.rgba8()[start..start + 3]
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| a.abs_diff(b) <= 8)
                {
                    ink += 1;
                }
            }
        }
        anyhow::ensure!(
            ink >= 3,
            "{name}: inherited SVG foreground is absent: {expected:?}, {ink} pixels"
        );
        rows.push(serde_json::json!({
            "mode": name,
            "width": bounds.width,
            "height": bounds.height,
            "foreground": expected,
            "foreground_pixels": ink,
        }));
    }
    Ok(rows)
}
