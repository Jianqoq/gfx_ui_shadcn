//! Compare the real control and popup in the same physical anchor used by the browser.
use super::*;

pub fn profile() -> anyhow::Result<Option<LayoutDirection>> {
    let Ok(value) = std::env::var("SHADCN_NATIVE_DIRECTION") else {
        return Ok(None);
    };
    match value.as_str() {
        "ltr" => Ok(Some(LayoutDirection::Ltr)),
        "rtl" => Ok(Some(LayoutDirection::Rtl)),
        _ => anyhow::bail!("Unknown Native Select direction {value}"),
    }
}

pub async fn capture(ui: &UiAutomation, direction: LayoutDirection) -> anyhow::Result<()> {
    let (style, mode, _) = selection();
    let flow = if direction.is_rtl() { "rtl" } else { "ltr" };
    let prefix = format!("artifacts/native-select-direction-{style}-{mode}-{flow}");
    ui.wait_for_id("select").visible().await?;
    ui.move_mouse((510., 310.)).await?;
    let mut phases = Vec::new();
    for phase in ["closed", "popup", "accepted"] {
        match phase {
            "popup" => {
                ui.find_by_id("select").await?.focus().await?;
                let (key, modifiers) = parse_key("Alt+ArrowDown");
                ui.set_modifiers(modifiers).await?;
                ui.press_key(key).await?;
                ui.set_modifiers(ModifiersState::empty()).await?;
            }
            "accepted" => {
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                ui.press_key(Key::Named(NamedKey::Enter)).await?;
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let state = read(ui).await?;
        let frame = format!("{prefix}-{phase}.png");
        ui.screenshot_full().await?.save(&frame)?;
        let sha256 = format!("{:x}", Sha256::digest(std::fs::read(&frame)?));
        phases.push(json!({"phase":phase,"owner":state["wrapper"]["box"],
            "value":state["value"],"open":state["open"],"events":state["events"],"frame":frame,"sha256":sha256}));
    }
    let executable = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_vec_pretty(&json!({
            "style":style,"mode":mode,"direction":flow,"phases":phases,
            "executable":format!("{:x}",Sha256::digest(executable))
        }))?,
    )?;
    Ok(())
}
