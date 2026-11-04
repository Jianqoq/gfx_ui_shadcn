//! Real primary/non-primary presses and releases outside the thumb, with presented framebuffers.
use super::*;
use gfx_ui::{automation::UiAutomation, input::MouseButton};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    ui.wait_for_id("slider").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    let mut phases = Vec::new();
    for op in [
        "initial",
        "press",
        "away",
        "release",
        "leave",
        "track-down",
        "track-away",
        "track-up",
        "right-press",
        "right-away",
        "right-up",
        "middle-press",
        "middle-away",
        "middle-up",
        "mixed-left",
        "mixed-right",
        "mixed-left-up",
        "mixed-right-up",
        "post-mixed-away",
        "outside-right",
        "outside-left",
        "outside-move",
        "outside-right-up",
        "outside-left-up",
        "captured-left",
        "captured-right",
        "captured-left-up",
        "captured-move",
        "captured-right-up",
        "disabled",
        "disabled-press",
        "disabled-away",
        "disabled-up",
    ] {
        if ["outside-right", "captured-right"].contains(&op) {
            ui.move_mouse((500., 350.)).await?;
            ui.mouse_down(MouseButton::Right).await?;
        } else if ["outside-left", "captured-left"].contains(&op) {
            ui.move_mouse(super::capture::point(&ui, "first").await?)
                .await?;
            ui.mouse_down(MouseButton::Left).await?;
        } else if op == "outside-move" {
            ui.move_mouse((500., 350.)).await?;
        } else if op == "captured-move" {
            let b = ui.find_by_id("control").await?.snapshot().await?.bounds;
            ui.move_mouse((b.x + b.width * 0.4, b.y + b.height * 0.5))
                .await?;
        } else if ["outside-right-up", "captured-right-up"].contains(&op) {
            ui.mouse_up(MouseButton::Right).await?;
        } else if ["outside-left-up", "captured-left-up"].contains(&op) {
            ui.mouse_up(MouseButton::Left).await?;
        } else if [
            "press",
            "track-down",
            "right-press",
            "middle-press",
            "mixed-left",
            "mixed-right",
            "disabled-press",
        ]
        .contains(&op)
        {
            let point = if op == "track-down" {
                let b = ui.find_by_id("control").await?.snapshot().await?.bounds;
                (b.x + b.width * 0.4, b.y + b.height * 0.5)
            } else {
                super::capture::point(&ui, "first").await?
            };
            ui.move_mouse(point).await?;
            ui.mouse_down(if ["right-press", "mixed-right"].contains(&op) {
                MouseButton::Right
            } else if op == "middle-press" {
                MouseButton::Middle
            } else {
                MouseButton::Left
            })
            .await?;
        } else if [
            "away",
            "track-away",
            "right-away",
            "middle-away",
            "post-mixed-away",
            "disabled-away",
        ]
        .contains(&op)
        {
            ui.move_mouse((500., 350.)).await?;
        } else if [
            "release",
            "track-up",
            "right-up",
            "middle-up",
            "mixed-left-up",
            "mixed-right-up",
            "disabled-up",
        ]
        .contains(&op)
        {
            ui.mouse_up(if ["right-up", "mixed-right-up"].contains(&op) {
                MouseButton::Right
            } else if op == "middle-up" {
                MouseButton::Middle
            } else {
                MouseButton::Left
            })
            .await?;
        } else if op == "leave" {
            ui.move_mouse((580., 380.)).await?;
        } else if op == "disabled" {
            ui.invoke_command("slider-paint.disable").await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("artifacts/native-slider-press-{style}-{mode}-{name}-{op}.png");
        // Observe the presented semantic state before screenshot capture can request another frame.
        let state = super::capture::read(&ui).await?;
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":state}));
    }
    let hash = format!(
        "{:x}",
        Sha256::digest(std::fs::read("tests/fixtures/slider-press-browser.json")?)
    );
    std::fs::write(
        format!("artifacts/native-slider-press-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"reference_sha256":hash,"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
