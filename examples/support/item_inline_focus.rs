//! Actual programmatic/keyboard/pointer focus, independent of focus-ring paint.
use super::{case_name, selection};
use gfx_ui_shadcn::{
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, MouseButton, NamedKey},
        semantics::SemanticRole,
    },
    style::Style,
    theme::Mode,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn anchors(ui: &UiAutomation) -> anyhow::Result<Vec<Value>> {
    let mut result = Vec::new();
    for link in ui.find_all_by_role(SemanticRole::Link).await? {
        let n = link.snapshot().await?;
        result.push(serde_json::json!({"href":n.url,"focused":n.focused,"box":{"x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height}}));
    }
    Ok(result)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = selection();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let name = case_name();
    let action = std::env::var("SHADCN_FOCUS_ACTION")?;
    let index = std::env::var("SHADCN_FOCUS_INDEX")
        .unwrap_or_else(|_| "0".into())
        .parse::<usize>()?;
    let reference = include_bytes!("../../tests/fixtures/inline-modality-browser.json");
    let oracle: Value = serde_json::from_slice(reference)?;
    let expected = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            r["style"] == style
                && r["mode"] == mode
                && r["name"] == name
                && r["action"] == action
                && r["index"] == index
        })
        .ok_or_else(|| {
            anyhow::anyhow!(
                "No browser modality observation for {style}/{mode}/{name}/{action}/{index}"
            )
        })?;
    ui.wait_for_id("description").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let prefix = format!("artifacts/native-inline-modality-{style}-{mode}-{name}-{action}-{index}");
    let description = ui.find_by_id("description").await?.snapshot().await?;
    let before = anchors(&ui).await?;
    ui.screenshot_full()
        .await?
        .save(format!("{prefix}-initial.png"))?;
    let targets = ui.find_all_by_role(SemanticRole::Link).await?;
    let target = targets
        .get(index)
        .ok_or_else(|| anyhow::anyhow!("Missing native anchor {index}"))?;
    match action.as_str() {
        "programmatic-hidden" => target.focus_with_visibility(false).await?,
        "programmatic-visible" => target.focus().await?,
        "keyboard" => {
            for _ in 0..=index {
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
        }
        "pointer" => {
            let p = &expected["pointer"];
            ui.click(
                (
                    p["x"].as_f64().unwrap() as f32,
                    p["y"].as_f64().unwrap() as f32,
                ),
                MouseButton::Left,
            )
            .await?;
            ui.move_mouse((740., 520.)).await?;
        }
        _ => anyhow::bail!("Unknown focus action {action}"),
    }
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let after = anchors(&ui).await?;
    let scroll = before[0]["box"]["y"].as_f64().unwrap() - after[0]["box"]["y"].as_f64().unwrap();
    let focused = target.is_focused().await?;
    ui.screenshot_full()
        .await?
        .save(format!("{prefix}-focused.png"))?;
    let wanted = expected["phases"][1]["state"]["scroll"].as_f64().unwrap();
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style":style,"mode":mode,"case":name,"action":action,"index":index,"focused":focused,
            "box":{"x":description.bounds.x,"y":description.bounds.y,"width":description.bounds.width,"height":description.bounds.height},
            "scroll":scroll,"before":before,"after":after,"case_sha256":format!("{:x}",Sha256::digest(include_bytes!("../../tests/fixtures/inline-description-cases.json"))),"reference_sha256":format!("{:x}",Sha256::digest(reference)),
            "all_assertions_completed":focused&&(scroll-wanted).abs()<0.03,
        }))?,
    )?;
    anyhow::ensure!(focused, "The requested anchor must own actual native focus");
    anyhow::ensure!(
        (scroll - wanted).abs() < 0.03,
        "{action}: native scroll {scroll}px, actual browser {wanted}px"
    );
    Ok(())
}
