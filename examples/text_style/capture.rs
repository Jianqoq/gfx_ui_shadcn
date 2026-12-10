use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::AutomationValue};
use serde_json::json;
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    let original = ui.semantics_snapshot().await?;
    let retained: Vec<_> = ["card", "title", "label", "title-text", "label-text"]
        .into_iter()
        .map(|id| (id, original.unique_node_by_automation_id(id).unwrap().id))
        .collect();
    let mut phases = Vec::new();
    for (phase, action, custom, step) in [
        ("initial", None, false, 0),
        ("styled", Some("apply"), true, 0),
        ("reset", Some("reset"), false, 0),
        ("restyled", Some("apply"), true, 0),
        ("palette", Some("palette"), true, 0),
        ("palette_reset", Some("reset"), false, 0),
        ("sized", Some("size"), false, 1),
        ("resized", Some("size"), false, 2),
        ("child", Some("size"), false, 3),
        ("small", Some("size"), false, 4),
        ("small_sized", Some("size"), false, 5),
        ("size_reset", Some("size"), false, 6),
    ] {
        if let Some(action) = action {
            ui.find_by_id(action).await?.click().await?;
        }
        ui.move_mouse((460., 280.)).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        // after_prepare precedes layout. Read the settled glyphs on the following frame.
        ui.render_frame().await?;
        let snapshot = ui.semantics_snapshot().await?;
        for (id, node) in &retained {
            anyhow::ensure!(snapshot.unique_node_by_automation_id(id).unwrap().id == *node);
        }
        let Some(AutomationValue::Text(metrics)) = &snapshot
            .unique_node_by_automation_id("metrics")
            .unwrap()
            .value
        else {
            anyhow::bail!("Missing actual prepared Text attributes");
        };
        let mut rows: Vec<serde_json::Value> = serde_json::from_str(metrics)?;
        anyhow::ensure!(rows.len() == 2);
        for row in &mut rows {
            anyhow::ensure!(
                row["fonts"]
                    .as_array()
                    .is_some_and(|fonts| !fonts.is_empty()),
                "{phase}: missing prepared glyph fonts: {row}"
            );
            let title = row["part"] == "title";
            anyhow::ensure!(row["family"] == if custom { "serif" } else { "Inter" });
            anyhow::ensure!(row["weight"] == if custom { 700 } else { 500 });
            let font = match step {
                1 | 5 => 18.,
                2 => 24.,
                3 => 28.,
                _ if title && step != 4 => 16.,
                _ => 14.,
            };
            anyhow::ensure!(row["font_size"] == font);
            let expected_face = if custom {
                "serif".to_owned()
            } else if font > 14. {
                format!("Shadcn Optical {font}")
            } else {
                "Inter".to_owned()
            };
            anyhow::ensure!(
                row["face"] == expected_face,
                "unexpected prepared face: {row}"
            );
            let leading = if title {
                if style == "nova" { 1.375 } else { 1.5 }
            } else {
                1.0
            };
            anyhow::ensure!(row["line_height"] == font * leading);
            let b = snapshot
                .unique_node_by_automation_id(&format!("{}-text", row["part"].as_str().unwrap()))
                .unwrap()
                .bounds;
            row["box"] = json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
        }
        let boxes: Vec<_> = ["card", "header", "title", "description", "content", "label"]
            .into_iter()
            .map(|id| {
                let b = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}})
            })
            .collect();
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-text-style-{style}-{mode}-{phase}.png"
        ))?;
        phases.push(json!({"phase":phase,"rows":rows,"boxes":boxes}));
    }
    std::fs::write(
        format!("artifacts/native-text-style-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"phases":phases,"capture_completed":true}),
        )?,
    )?;
    println!("Native authored root text states verified for {style}/{mode}.");
    Ok(())
}
