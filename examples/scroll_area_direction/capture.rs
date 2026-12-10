//! Real native pointer input and observed geometry, never substituted browser state.
use super::*;
pub(super) async fn bounds(ui: &UiAutomation, id: &str) -> anyhow::Result<AutomationBounds> {
    ui.semantics_snapshot()
        .await?
        .nodes
        .into_iter()
        .find(|n| n.visible && n.automation_id.as_deref() == Some(id))
        .map(|n| n.bounds)
        .ok_or_else(|| anyhow::anyhow!("Missing {id}"))
}
pub(super) fn rect(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
pub(super) async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let s = ui.semantics_snapshot().await?;
    let status = s
        .nodes
        .iter()
        .find(|n| n.automation_id.as_deref() == Some("status"))
        .ok_or_else(|| anyhow::anyhow!("Missing status"))?;
    let Some(AutomationValue::Text(text)) = &status.value else {
        anyhow::bail!("Missing status value")
    };
    let mut value: Value = serde_json::from_str(text)?;
    for id in ["horizontal", "thumb", "content"] {
        value[id] = rect(bounds(ui, id).await?);
    }
    Ok(value)
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, case) = choice();
    if let Some(fractional) = fractional::Case::read()? {
        return fractional::capture(ui, &style, &mode, &case, &fractional.id).await;
    }
    let rail_case = std::env::var("SHADCN_RAIL_CSS_CASE").ok();
    let scene = if let Some(rail_case) = &rail_case {
        format!("rail-css-{}-{rail_case}", case.split('-').next().unwrap())
    } else {
        format!("direction-{case}")
    };
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    ui.wait_for_id("area").visible().await?;
    let mut phases = Vec::new();
    let standard = [
        "initial",
        "move",
        "context-flip",
        "track",
        "wheel",
        "drag",
        "context-reset",
        "rewind",
        "css-flip",
        "move-flipped",
        "css-flip-scrolled",
    ];
    let rail = [
        "initial",
        "move",
        "rail-flip",
        "track",
        "drag",
        "rail-reset",
        "move-reset",
    ];
    let ops: &[&str] = if rail_case.is_some() {
        &rail
    } else {
        &standard
    };
    for &op in ops {
        match op {
            "move" | "move-flipped" | "move-reset" => ui.find_by_id("move").await?.click().await?,
            "context-flip" | "context-reset" | "rail-flip" | "rail-reset" => {
                ui.find_by_id("context").await?.click().await?
            }
            "rewind" => ui.find_by_id("rewind").await?.click().await?,
            "css-flip" | "css-flip-scrolled" => ui.find_by_id("css").await?.click().await?,
            "track" => {
                let b = bounds(&ui, "horizontal").await?;
                let t = bounds(&ui, "thumb").await?;
                let x = if t.x > b.x + 4. {
                    b.x + 3.
                } else {
                    b.x + b.width - 3.
                };
                ui.mouse_down_at((x, b.y + b.height / 2.), MouseButton::Left)
                    .await?;
                ui.mouse_up(MouseButton::Left).await?;
            }
            "wheel" => {
                let b = bounds(&ui, "horizontal").await?;
                ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2.))
                    .await?;
                ui.scroll(-0.8, 0.).await?;
            }
            "drag" => {
                let b = bounds(&ui, "thumb").await?;
                let (x, y) = (b.x + b.width / 2., b.y + b.height / 2.);
                ui.mouse_down_at((x, y), MouseButton::Left).await?;
                ui.move_mouse((x + 8., y)).await?;
                ui.mouse_up(MouseButton::Left).await?;
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        if rail_case.is_some() {
            scroll_area_refresh::refresh(&ui).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
        }
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    let reference = if rail_case.is_some() {
        "artifacts/scroll-area-rail-css-browser.json"
    } else {
        "tests/fixtures/scroll-area-direction-browser.json"
    };
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"scene":scene,"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(reference)?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
