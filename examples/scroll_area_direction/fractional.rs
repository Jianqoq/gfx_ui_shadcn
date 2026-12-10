use super::capture::{bounds, read, rect};
use super::{MouseButton, ScrollArea, ScrollBar, Sha256, UiAutomation, json, scroll_area_refresh};
use gfx_ui_shadcn::gfx_ui::{build::Widget, layout::StyleExt, prelude::*};
use serde_json::Value;
use sha2::Digest;
use std::time::Duration;

const CASES: &str = include_str!("../../tests/fixtures/scroll-area-fractional-cases.json");

pub(super) struct Case {
    pub id: String,
    pub left: f32,
    pub area: [f32; 2],
    pub content: [f32; 2],
    horizontal_width: Option<f32>,
    horizontal_height: f32,
    vertical_width: f32,
    vertical_height: f32,
    thumb_width: Option<f32>,
    thumb_height: Option<f32>,
}

impl Case {
    pub(super) fn read() -> anyhow::Result<Option<Self>> {
        let Ok(id) = std::env::var("SHADCN_FRACTIONAL_CASE") else {
            return Ok(None);
        };
        let fixtures: Value = serde_json::from_str(CASES)?;
        let v = fixtures
            .get(&id)
            .ok_or_else(|| anyhow::anyhow!("Unknown fractional scrollbar case {id}"))?;
        let optional = |name: &str| v[name].as_f64().map(|value| value as f32);
        let number = |name: &str| optional(name).ok_or_else(|| anyhow::anyhow!("Missing {name}"));
        Ok(Some(Self {
            id,
            left: number("left")?,
            area: serde_json::from_value(v["area"].clone())?,
            content: serde_json::from_value(v["content"].clone())?,
            horizontal_width: optional("horizontal_width"),
            horizontal_height: number("horizontal_height")?,
            vertical_width: number("vertical_width")?,
            vertical_height: number("vertical_height")?,
            thumb_width: optional("thumb_width"),
            thumb_height: optional("thumb_height"),
        }))
    }

    pub(super) fn style_rails<C: Widget + StyleExt>(
        &self,
        area: &mut ScrollArea<C>,
        horizontal: &mut ScrollBar,
    ) {
        horizontal.height(px(self.horizontal_height));
        if let Some(width) = self.horizontal_width {
            horizontal.width(px(width));
        }
        if let Some(width) = self.thumb_width {
            horizontal.thumb_mut().width(px(width));
        }
        let vertical = &mut area.inner.vertical;
        vertical
            .width(px(self.vertical_width))
            .height(px(self.vertical_height));
        vertical.automation_id("vertical");
        let thumb = vertical.thumb_mut();
        thumb.automation_id("vertical-thumb");
        if let Some(height) = self.thumb_height {
            thumb.height(px(height));
        }
        area.inner.corner.automation_id("corner");
        area.inner.viewport.automation_id("viewport");
    }
}

pub(super) async fn capture(
    ui: UiAutomation,
    style: &str,
    mode: &str,
    directions: &str,
    case: &str,
) -> anyhow::Result<()> {
    let css = directions.split('-').next().unwrap();
    let scene = format!("fractional-{css}-{case}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    ui.wait_for_id("area").visible().await?;
    let mut phases = Vec::new();
    for op in [
        "initial", "move", "rewind", "h-track", "h-drag", "v-track", "v-drag",
    ] {
        match op {
            "move" | "rewind" => ui.find_by_id(op).await?.click().await?,
            "h-track" | "v-track" | "h-drag" | "v-drag" => {
                let horizontal = op.starts_with('h');
                let drag = op.ends_with("drag");
                let id = match (horizontal, drag) {
                    (true, false) => "horizontal",
                    (true, true) => "thumb",
                    (false, false) => "vertical",
                    (false, true) => "vertical-thumb",
                };
                let b = bounds(&ui, id).await?;
                let (x, y) = ((b.x + b.width / 2.).round(), (b.y + b.height / 2.).round());
                ui.mouse_down_at((x, y), MouseButton::Left).await?;
                if drag {
                    let end = if horizontal { (x + 8., y) } else { (x, y + 8.) };
                    ui.move_mouse(end).await?;
                }
                ui.mouse_up(MouseButton::Left).await?;
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        scroll_area_refresh::refresh(&ui).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let mut state = read(&ui).await?;
        for id in ["vertical", "vertical-thumb", "corner", "viewport"] {
            state[id] = rect(bounds(&ui, id).await?);
        }
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op, "frame":frame, "state":state}));
    }
    let reference = std::fs::read("artifacts/scroll-area-fractional-browser.json")?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,
            "mode":mode,
            "scene":scene,
            "phases":phases,
            "capture_completed":true,
            "reference_sha256":format!("{:x}", Sha256::digest(reference)),
            "full_component_parity":false,
        }))?,
    )?;
    Ok(())
}
