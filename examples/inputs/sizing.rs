use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, ModifiersState, NamedKey},
    semantics::AutomationBounds,
};
use serde_json::json;

pub const PLACEHOLDER: &str = "One\nTwo\nThree\nFour";
const VALUE: &str = "One\nTwo\nThree\nFour\nFive\nSix";

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_FIELD_SIZING").is_some()
}

pub fn window_width() -> u32 {
    match std::env::var("SHADCN_FIELD_SIZING").as_deref() {
        Ok("640") => 640,
        _ => 920,
    }
}

async fn bounds(ui: &UiAutomation, id: &str) -> anyhow::Result<AutomationBounds> {
    Ok(ui.find_by_id(id).await?.snapshot().await?.bounds)
}

async fn offset(ui: &UiAutomation, viewport: &str, content: &str) -> anyhow::Result<(f32, f32)> {
    let viewport = bounds(ui, viewport).await?;
    let content = bounds(ui, content).await?;
    Ok((viewport.x - content.x, viewport.y - content.y))
}

async fn control_key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    let result = ui.press_key(Key::Named(key)).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(result?)
}

pub fn scenario() -> AutomationScenario {
    AutomationScenario::new("native-text-field-sizing").step(
        "Measure native sizing, keyboard reveal and wheel scroll",
        |ui| async move {
            let width = window_width();
            let leading = if width < 768 { 24.0 } else { 20.0 };
            let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
            let mut profiles = Vec::new();
            for mode in ["light", "dark"] {
                let id = format!("{mode}-textarea");
                let area = ui.find_by_id(&id).await?;
                let initial = area.snapshot().await?.bounds;
                let viewport = format!("{id}-viewport");
                let content = format!("{id}-content");
                anyhow::ensure!(
                    (initial.height - (4.0 * leading + 18.0)).abs() < 0.1,
                    "{initial:?}"
                );
                area.set_value("Short").await?;
                let short = area.snapshot().await?.bounds.height;
                anyhow::ensure!(short == 64.0, "short height: {short}");
                area.set_value("").await?;
                let cleared = area.snapshot().await?.bounds.height;
                anyhow::ensure!(cleared == initial.height, "clear height: {cleared}");

                let grip = (
                    initial.x + initial.width - 5.0,
                    initial.y + initial.height - 5.0,
                );
                ui.drag(grip, (grip.0, grip.1 + 70.0 - initial.height), 8)
                    .await?;
                let fixed = area.snapshot().await?.bounds.height;
                anyhow::ensure!((fixed - 70.0).abs() <= 1., "resized height: {fixed}");
                area.set_value(VALUE).await?;
                area.focus().await?;
                control_key(&ui, NamedKey::Home).await?;
                let start = offset(&ui, &viewport, &content).await?.1;
                control_key(&ui, NamedKey::End).await?;
                let end = offset(&ui, &viewport, &content).await?.1;
                let visible = bounds(&ui, &viewport).await?;
                let caret = bounds(&ui, &format!("{id}-caret")).await?;
                anyhow::ensure!(
                    start.abs() <= 1. && end > start + leading,
                    "textarea offsets: {start}, {end}"
                );
                anyhow::ensure!(
                    caret.y >= visible.y - 1.0
                        && caret.y + caret.height <= visible.y + visible.height + 1.0,
                    "textarea caret {caret:?} outside viewport {visible:?}"
                );
                area.scroll(0.0, -5.0).await?;
                let bottom = offset(&ui, &viewport, &content).await?.1;
                anyhow::ensure!(
                    (bottom - (6.0 * leading - visible.height)).abs() <= 1.0,
                    "textarea bottom: {bottom}"
                );
                area.scroll(0.0, 5.0).await?;
                let wheel = offset(&ui, &viewport, &content).await?.1;
                anyhow::ensure!(
                    wheel.abs() <= 1.0 && area.snapshot().await?.focused,
                    "textarea wheel: {wheel}"
                );
                ui.type_text("!").await?;
                area.wait().value(format!("{VALUE}!")).await?;
                let edited = offset(&ui, &viewport, &content).await?.1;
                anyhow::ensure!(
                    edited > wheel + leading,
                    "typing after scrolling did not reveal the caret: {edited}"
                );
                area.set_value("Short").await?;
                let clamped = offset(&ui, &viewport, &content).await?.1;
                anyhow::ensure!(clamped.abs() <= 1.0, "short textarea offset: {clamped}");

                let input = ui.find_by_id(&format!("{mode}-input-empty")).await?;
                let input_viewport = format!("{mode}-viewport-empty");
                let input_content = format!("{mode}-content-empty");
                input
                    .set_value("Long single-line input ".repeat(7).trim_end())
                    .await?;
                input.focus().await?;
                ui.press_key(Key::Named(NamedKey::End)).await?;
                let input_end = offset(&ui, &input_viewport, &input_content).await?.0;
                ui.press_key(Key::Named(NamedKey::Home)).await?;
                let input_start = offset(&ui, &input_viewport, &input_content).await?.0;
                let input_width = bounds(&ui, &input_viewport).await?.width;
                anyhow::ensure!(
                    input_end > 0. && input_start.abs() <= 2.0,
                    "input offsets: {input_end}, {input_start}"
                );
                profiles.push(json!({"mode": mode, "width": width, "style": style,
                    "empty": initial.height, "short": short, "cleared": cleared, "fixed": fixed,
                    "start": start, "end": end, "bottom": bottom, "wheel": wheel,
                    "edited": edited, "clamped": clamped,
                    "viewport": visible.height, "inputWidth": input_width,
                    "inputEnd": input_end, "inputStart": input_start}));
            }
            let report = serde_json::to_string_pretty(&profiles)?;
            std::fs::write(
                format!("artifacts/native-text-field-sizing-{style}-{width}.json"),
                report + "\n",
            )?;
            Ok(())
        },
    )
}
