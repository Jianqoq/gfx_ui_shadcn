//! Read actual native semantic focus, geometry and pointer proposals, plus real framebuffer images.
use super::*;
use gfx_ui::{
    automation::{AutomationSelector, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationBounds, AutomationValue, SemanticRole},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn rect(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
pub(super) async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let control = snapshot
        .unique_node_by_automation_id("control")
        .ok_or_else(|| anyhow::anyhow!("Missing control"))?;
    Ok(
        json!({"control":{"box":rect(control.bounds)}, "thumbs":snapshot.nodes.iter().filter(|n|n.role==SemanticRole::Slider).map(|n| json!({"box":rect(n.bounds),"now":match n.value {Some(AutomationValue::Number(v))=>Some(v),_=>None},"focused":n.focused})).collect::<Vec<_>>() }),
    )
}
pub(super) async fn point(ui: &UiAutomation, kind: &str) -> anyhow::Result<(f32, f32)> {
    let snapshot = ui.semantics_snapshot().await?;
    let b = snapshot
        .nodes
        .iter()
        .find(|n| n.role == SemanticRole::Slider)
        .ok_or_else(|| anyhow::anyhow!("Missing thumb"))?
        .bounds;
    let c = snapshot
        .unique_node_by_automation_id("control")
        .ok_or_else(|| anyhow::anyhow!("Missing control"))?
        .bounds;
    Ok(match kind {
        "outer" => (b.x - 4., b.y + b.height / 2.),
        "first" => (b.x + b.width / 2., b.y + b.height / 2.),
        _ => (
            c.x + c.width * if kind == "drag" { 0.6 } else { 0.3 },
            c.y + c.height / 2.,
        ),
    })
}
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../tests/fixtures/slider-paint-cases.json"))?;
    let spec = cases
        .iter()
        .find(|s| s["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Missing paint case"))?;
    ui.wait_for_id("slider").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    let mut phases = Vec::new();
    for op in [
        "initial",
        "hover-first",
        "hover-outer",
        "press-outer",
        "release-outer",
        "leave",
        "tab-first",
        "press-focused",
        "release-focused",
        "arrow",
        "tab-next",
        "blur",
        "focus-last",
        "press-center",
        "release-center",
        "track-down",
        "drag",
        "release",
        "disable",
        "enable",
    ] {
        match op {
            "hover-first" | "hover-outer" => {
                ui.move_mouse(
                    point(
                        &ui,
                        if op == "hover-first" {
                            "first"
                        } else {
                            "outer"
                        },
                    )
                    .await?,
                )
                .await?;
            }
            "leave" => {
                ui.move_mouse((580., 380.)).await?;
            }
            "tab-first" => {
                ui.find_by_id("before").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
            "arrow" => {
                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            }
            "tab-next" if spec["disabled"] != true => {
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
            "blur" => {
                ui.find_by_id("after").await?.focus().await?;
            }
            "focus-last" if spec["disabled"] != true => {
                let count = ui
                    .count(AutomationSelector::by_role(SemanticRole::Slider))
                    .await?;
                ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(count - 1))
                    .await?
                    .focus()
                    .await?;
            }
            "press-outer" | "press-focused" | "press-center" | "track-down" => {
                ui.move_mouse(
                    point(
                        &ui,
                        if op == "press-outer" {
                            "outer"
                        } else if op == "track-down" {
                            "track"
                        } else {
                            "first"
                        },
                    )
                    .await?,
                )
                .await?;
                ui.mouse_down(MouseButton::Left).await?;
            }
            "drag" => {
                ui.move_mouse(point(&ui, "drag").await?).await?;
            }
            "release-outer" | "release-focused" | "release-center" | "release" => {
                ui.mouse_up(MouseButton::Left).await?;
            }
            "disable" | "enable" => {
                ui.invoke_command(format!("slider-paint.{op}")).await?;
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = if ["range", "overlap"].contains(&name.as_str())
            && ["hover-outer", "tab-first", "focus-last", "press-center"].contains(&op)
        {
            let frame = format!("artifacts/native-slider-paint-{style}-{mode}-{name}-{op}.png");
            ui.screenshot_full().await?.save(&frame)?;
            Some(frame)
        } else {
            None
        };
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    let reference_sha256 = format!(
        "{:x}",
        Sha256::digest(std::fs::read("tests/fixtures/slider-paint-browser.json")?)
    );
    std::fs::write(
        format!("artifacts/native-slider-paint-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"reference_sha256":reference_sha256,"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
