//! Pause the native focus transition at the same times as the Chromium recorder.
use super::*;

use gfx_ui::{Command as WindowCommand, ids::ElementId};

pub(super) const CASE: &str = "styled-focus-ring";

pub(super) fn register(
    ctx: &mut BuildContext,
    owner: ElementId,
    viewport: ElementId,
) -> anyhow::Result<()> {
    for ms in [0, 30, 75, 150] {
        ctx.register_command(
            owner,
            &WindowCommand::new(
                format!("focus-ring.{ms}"),
                "Sample viewport focus ring",
                move |event| {
                    let ctx = event.build_context()?;
                    ctx.motion_manager.update_animations()?;
                    for id in ctx.motion_manager.get_component_animations(&viewport) {
                        ctx.motion_manager.pause_animation(id);
                    }
                    ctx.motion_manager
                        .seek_component_animations(&viewport, Duration::from_millis(ms))?;
                    ctx.motion_manager.update_animations()?;
                    Ok(())
                },
            ),
        )?;
    }
    Ok(())
}

pub(super) async fn capture(ui: UiAutomation, style: String, mode: String) -> anyhow::Result<()> {
    ui.wait_for_id("area").visible().await?;
    let prefix = format!("artifacts/scroll-area-focus-ring-native-{style}-{mode}");
    let mut phases = Vec::new();
    for (phase, start, ms) in [
        ("initial", None, None),
        ("focus-0", Some(NamedKey::Tab), Some(0)),
        ("focus-30", None, Some(30)),
        ("focus-75", None, Some(75)),
        ("focus-150", None, Some(150)),
        ("blur-0", Some(NamedKey::Tab), Some(0)),
        ("blur-75", None, Some(75)),
        ("blur-150", None, Some(150)),
        ("pointer", None, None),
    ] {
        if let Some(key) = start {
            ui.press_key(Key::Named(key)).await?;
        }
        if phase == "pointer" {
            ui.click((90., 75.), MouseButton::Left).await?;
        }
        if let Some(ms) = ms {
            ui.invoke_command(format!("focus-ring.{ms}")).await?;
        }
        ui.render_frame().await?;
        let node = ui.find_by_id("viewport").await?.snapshot().await?;
        let frame = format!("{prefix}-{phase}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({
            "phase": phase,
            "viewport": [node.bounds.x, node.bounds.y, node.bounds.width, node.bounds.height],
            "focused": node.focused,
            "frame": frame,
        }));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!(phases))?,
    )?;
    Ok(())
}
