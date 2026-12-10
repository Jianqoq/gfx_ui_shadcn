//! The visible thumb may allow the same press to reach the rail underneath.
use super::{position, value};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
};
use serde_json::json;

pub(super) fn passive() -> bool {
    std::env::var_os("SHADCN_DUPLICATE_THUMB_TARGET").is_some_and(|value| value == "passive")
}

pub(super) async fn capture(ui: &UiAutomation, axis: &str) -> anyhow::Result<()> {
    let horizontal = axis == "horizontal";
    let (key, initial, expected) = if horizontal {
        (NamedKey::ArrowRight, [40, 0], [94, 0])
    } else {
        (NamedKey::ArrowDown, [0, 40], [0, 71])
    };
    let passive = passive();
    let expected = json!(if passive { expected } else { initial });
    let viewport = ui.find_by_id("viewport").await?;
    viewport.focus_with_visibility(true).await?;
    ui.press_key(Key::Named(key)).await?;
    ui.wait_for_id("status")
        .value(json!(initial).to_string().as_str())
        .await?;

    let thumb = ui.find_by_id("extra-thumb").await?.snapshot().await?.bounds;
    let point = position(thumb, horizontal, 0.75);
    ui.move_mouse(point).await?;
    ui.mouse_down(MouseButton::Left).await?;
    ui.render_frame().await?;
    let pressed = value(ui, horizontal).await?;
    ui.mouse_up(MouseButton::Left).await?;
    ui.render_frame().await?;
    let released = value(ui, horizontal).await?;
    anyhow::ensure!(
        pressed["offset"] == expected && released["offset"] == expected,
        "{axis} thumb at {point:?} (pointer transparency: {passive}) expected {expected}, got {} on press and {} on release",
        pressed["offset"],
        released["offset"]
    );
    println!("{axis} thumb (pointer transparency: {passive}): {initial:?} -> {expected}");
    Ok(())
}
