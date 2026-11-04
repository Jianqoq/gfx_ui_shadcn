//! Real native wheel and deadline observations; source attributes are independently checked by unit tests.
use super::*;
async fn delay(ms: u64) {
    gfx_ui::lib::tokio::time::sleep(Duration::from_millis(ms)).await;
}
async fn bounds(
    ui: &UiAutomation,
    id: &str,
) -> anyhow::Result<Option<gfx_ui::semantics::AutomationBounds>> {
    Ok(ui
        .semantics_snapshot()
        .await?
        .nodes
        .into_iter()
        .find(|n| n.visible && n.automation_id.as_deref() == Some(id))
        .map(|n| n.bounds))
}
pub async fn capture(
    ui: UiAutomation,
    style: String,
    mode: String,
    scene: String,
) -> anyhow::Result<()> {
    ui.wait_for_id("area").visible().await?;
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    let rtl = scene.ends_with("rtl");
    let mut phases = Vec::new();
    let mut thumb = None;
    for op in [
        "initial",
        "programmatic",
        "hover",
        "wheel-y",
        "settled-xy",
        "wheel-x",
        "after-120",
        "settled-x",
        "rail-wheel-y",
        "rail-wheel-x",
        "settled-rail",
        "thumb-down",
        "thumb-drag",
        "thumb-up",
        "leave",
    ] {
        match op {
            "initial" | "leave" => ui.move_mouse((500., 280.)).await?,
            "programmatic" => ui.find_by_id("move").await?.click().await?,
            "hover" => ui.move_mouse((100., 100.)).await?,
            "wheel-y" => ui.scroll(0., -1.).await?,
            "wheel-x" => ui.scroll(if rtl { 1. } else { -1. }, 0.).await?,
            "settled-xy" | "settled-rail" => delay(600).await,
            "settled-x" => delay(480).await,
            "after-120" => delay(120).await,
            "rail-wheel-y" => {
                if let Some(b) = bounds(&ui, "horizontal").await? {
                    ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2.))
                        .await?;
                    ui.scroll(0., -1.).await?;
                }
            }
            "rail-wheel-x" => {
                if bounds(&ui, "horizontal").await?.is_some() {
                    ui.scroll(if rtl { 1. } else { -1. }, 0.).await?;
                }
            }
            "thumb-down" => {
                thumb = bounds(&ui, "vertical-thumb").await?;
                if let Some(b) = thumb {
                    ui.mouse_down_at((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
                        .await?;
                }
            }
            "thumb-drag" => {
                if let Some(b) = thumb {
                    ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2. + 18.))
                        .await?;
                }
            }
            "thumb-up" if thumb.is_some() => {
                ui.mouse_up(MouseButton::Left).await?;
            }
            _ => {}
        }
        let all = read(&ui).await?;
        let mut activity = all["activity"].clone();
        if all["horizontal"].is_null() {
            activity["x"] = Value::Null;
        }
        if all["vertical"].is_null() {
            activity["y"] = Value::Null;
        }
        if all["horizontal"].is_null() && all["vertical"].is_null() {
            activity["hovering"] = Value::Null;
        }
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(
            json!({"op":op,"frame":frame,"state":{"offset":all["offset"],"activity":activity}}),
        );
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"scene":scene,"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/scroll-area-activity-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
