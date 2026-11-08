use super::super::*;
use gfx_ui::{
    input::{Ime, Key, ModifiersState, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn reading(ui: &UiAutomation) -> anyhow::Result<Value> {
    let tree = ui.semantics_snapshot().await?;
    let status = tree.unique_node_by_automation_id("status").unwrap();
    let Some(AutomationValue::Text(value)) = &status.value else {
        anyhow::bail!("Missing color state")
    };
    let mut packet: Value = serde_json::from_str(value)?;
    if let Some(hex) = tree.unique_node_by_automation_id("hex") {
        packet["hex_id"] = json!(format!("{:?}", hex.id));
        packet["hex_focused"] = json!(hex.focused);
        packet["hex_native"] = json!(match &hex.value {
            Some(AutomationValue::Text(v)) => Some(v),
            _ => None,
        });
    }
    Ok(packet)
}
async fn record(ui: &UiAutomation, phases: &mut Vec<Value>, op: &str) -> anyhow::Result<Value> {
    let state = reading(ui).await?;
    phases.push(json!({"op":op,"state":state}));
    Ok(state)
}
async fn open(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("area").visible().await?;
    ui.find_by_name("Saturation (%)").await?.focus().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    Ok(())
}
async fn chord(ui: &UiAutomation, letter: &str) -> anyhow::Result<()> {
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    ui.press_key(Key::Character(letter.into())).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = choice();
    let prefix = format!("artifacts/native-color-picker-{style}-{mode}");
    ui.wait_for_id("trigger").visible().await?;
    open(&ui).await?;
    let mut phases = Vec::new();
    let initial = record(&ui, &mut phases, "initial").await?;
    anyhow::ensure!(initial["committed"] == json!([24, 96, 192, 128]));
    let pictures = vec![format!("{prefix}.png"), format!("{prefix}-sv.png")];
    ui.screenshot_full().await?.save(&pictures[0])?;
    ui.invoke_command("color.reset").await?;
    ui.find_by_name("Saturation (%)").await?.focus().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let area = ui.find_by_id("area").await?.snapshot().await?.bounds;
    ui.screenshot_full().await?.save(&pictures[1])?;
    let from = (area.x + area.width * 0.25, area.y + area.height * 0.75);
    let to = (area.x + area.width * 0.75, area.y + area.height * 0.25);
    ui.drag(from, to, 16).await?;
    let dragged = record(&ui, &mut phases, "sv-drag").await?;
    anyhow::ensure!((dragged["saturation"].as_f64().unwrap() - 0.75).abs() < 0.0001);
    anyhow::ensure!((dragged["brightness"].as_f64().unwrap() - 0.75).abs() < 0.0001);
    anyhow::ensure!(
        dragged["preview"] == json!([191, 48, 48, 255])
            && dragged["committed"] == json!([255, 255, 255, 255])
    );
    for (id, name, key, maximum) in [
        ("hue", "Hue (degrees)", "hue", 360.),
        ("alpha", "Alpha (0–255)", "alpha", 255.),
    ] {
        let bounds = ui.find_by_id(id).await?.snapshot().await?.bounds;
        let thumb = ui.find_by_name(name).await?.snapshot().await?.bounds;
        // The source Slider keeps the thumb inside its control. Derive the usable
        // travel from committed native geometry, including either authored thumb size.
        let expected =
            (f64::from((bounds.width * 0.8 - thumb.width * 0.5) / (bounds.width - thumb.width))
                * maximum)
                .round();
        ui.drag(
            (
                bounds.x + bounds.width * 0.2,
                bounds.y + bounds.height * 0.5,
            ),
            (
                bounds.x + bounds.width * 0.8,
                bounds.y + bounds.height * 0.5,
            ),
            16,
        )
        .await?;
        let dragged = record(&ui, &mut phases, &format!("{id}-drag")).await?;
        anyhow::ensure!(
            (dragged[key].as_f64().unwrap() - expected).abs() <= 1.,
            "{id} pointer mapping: {dragged}"
        );
    }
    ui.find_by_name("Hue (degrees)").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    ui.press_key(Key::Named(NamedKey::ArrowLeft)).await?;
    let hue = record(&ui, &mut phases, "hue-keyboard").await?;
    anyhow::ensure!(hue["hue"] == 359.);
    ui.find_by_name("Alpha (0–255)")
        .await?
        .set_value(0.)
        .await?;
    let zero = record(&ui, &mut phases, "alpha-zero").await?;
    anyhow::ensure!(zero["alpha"] == 0 && zero["preview"][0] == 191);
    ui.find_by_name("Alpha (0–255)").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    let one = record(&ui, &mut phases, "alpha-keyboard").await?;
    anyhow::ensure!(one["alpha"] == 1);
    for id in ["hue", "alpha", "area"] {
        ui.invoke_command("color.replace-next-preview").await?;
        let bounds = ui.find_by_id(id).await?.snapshot().await?.bounds;
        ui.drag(
            (
                bounds.x + bounds.width * 0.2,
                bounds.y + bounds.height * 0.5,
            ),
            (
                bounds.x + bounds.width * 0.9,
                bounds.y + bounds.height * 0.5,
            ),
            16,
        )
        .await?;
        let reset = record(&ui, &mut phases, &format!("source-during-atomic-{id}")).await?;
        anyhow::ensure!(
            reset["preview"] == json!([1, 35, 171, 128]) && reset["drawing"] == reset["committed"],
            "{id} old gesture overwrote source publication: {reset}"
        );
    }
    ui.find_by_id("hex").await?.focus().await?;
    chord(&ui, "a").await?;
    ui.type_text("#BAD").await?;
    let invalid = record(&ui, &mut phases, "invalid-hex").await?;
    anyhow::ensure!(invalid["valid"] == false && invalid["hex"] == "#BAD");
    anyhow::ensure!(ui.find_by_id("apply").await?.snapshot().await?.disabled);
    let identity = invalid["hex_id"].clone();
    ui.invoke_command("color.source").await?;
    let replaced = record(&ui, &mut phases, "source-while-focused").await?;
    anyhow::ensure!(
        replaced["hex_native"] == "#0123AB80"
            && replaced["hex_id"] == identity
            && replaced["hex_focused"] == true
    );
    ui.ime(Ime::Preedit("秘密".into(), Some((6, 6)))).await?;
    let preedit = record(&ui, &mut phases, "preedit").await?;
    anyhow::ensure!(preedit["hex"] == "#0123AB80" && preedit["hex_native"] != "#0123AB80");
    ui.invoke_command("color.source").await?;
    let reset = record(&ui, &mut phases, "same-byte-reset").await?;
    anyhow::ensure!(reset["hex_native"] == "#0123AB80" && reset["hex_id"] == identity);
    chord(&ui, "z").await?;
    let undo = record(&ui, &mut phases, "undo-after-reset").await?;
    anyhow::ensure!(undo["hex_native"] == "#0123AB80");
    ui.find_by_id("hex").await?.set_value("#AABBCC11").await?;
    let ready = record(&ui, &mut phases, "valid-hex").await?;
    anyhow::ensure!(
        ready["valid"] == true
            && ready["dirty"] == true
            && ready["committed"] == json!([1, 35, 171, 128])
    );
    ui.find_by_id("apply").await?.click().await?;
    let applied = record(&ui, &mut phases, "apply").await?;
    anyhow::ensure!(
        applied["committed"] == json!([170, 187, 204, 17])
            && applied["drawing"] == applied["committed"]
            && applied["open"] == false
    );
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    open(&ui).await?;
    ui.find_by_name("Alpha (0–255)")
        .await?
        .set_value(0.)
        .await?;
    ui.find_by_id("cancel").await?.click().await?;
    let canceled = record(&ui, &mut phases, "cancel").await?;
    anyhow::ensure!(
        canceled["committed"] == json!([170, 187, 204, 17])
            && canceled["drawing"] == canceled["committed"]
            && canceled["open"] == false
    );
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    open(&ui).await?;
    ui.find_by_id("hex").await?.set_value("#FF0000FF").await?;
    ui.click((560., 420.), MouseButton::Left).await?;
    let outside = record(&ui, &mut phases, "outside-close").await?;
    anyhow::ensure!(outside["open"] == false && outside["drawing"] == outside["committed"]);
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    open(&ui).await?;
    ui.invoke_command("color.disable").await?;
    let disabled = record(&ui, &mut phases, "disabled").await?;
    anyhow::ensure!(disabled["disabled"] == true);
    for name in [
        "Saturation (%)",
        "Brightness (%)",
        "Hue (degrees)",
        "Alpha (0–255)",
    ] {
        anyhow::ensure!(ui.find_by_name(name).await?.snapshot().await?.disabled);
    }
    ui.invoke_command("color.disable").await?;
    ui.find_by_id("cancel").await?.click().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_vec_pretty(&json!({
            "capture_completed":true,"capture_id":std::env::var("SHADCN_CAPTURE_ID").unwrap_or_default(),
            "style":style,"mode":mode,"phases":phases,"pictures":pictures,
            "area":{"x":area.x,"y":area.y,"width":area.width,"height":area.height},
            "native_executable_sha256":format!("{:x}",Sha256::digest(std::fs::read(std::env::current_exe()?)?))
        }))?,
    )?;
    Ok(())
}
