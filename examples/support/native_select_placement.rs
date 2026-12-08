//! Measure the actual native popup and verify the relocated pointer targets.
use super::*;
use anyhow::Context;
use gfx_ui::{
    input::MouseButton,
    layout::StyleExt,
    prelude::{absolute, px},
    semantics::SemanticRole,
};
use gfx_ui_shadcn::native_select::NativeSelect;

pub const VIEWPORT: (u32, u32) = (520, 320);

pub fn edge() -> anyhow::Result<Option<(&'static str, f32)>> {
    let Ok(value) = std::env::var("SHADCN_NATIVE_PLACEMENT") else {
        return Ok(None);
    };
    match value.as_str() {
        "top" => Ok(Some(("top", 24.))),
        "bottom" => Ok(Some(("bottom", 260.))),
        _ => anyhow::bail!("Unknown Native Select placement edge {value}"),
    }
}

pub fn place(select: &mut NativeSelect, top: f32) {
    select
        .position(absolute())
        .inset_left(px(24.))
        .inset_top(px(top));
}

async fn read_state(ui: &UiAutomation) -> anyhow::Result<Value> {
    let mut state = read(ui).await?;
    let control = ui.find_by_id("select").await?.snapshot().await?;
    let Some(AutomationValue::Text(caption)) = control.value else {
        anyhow::bail!("Missing Native Select caption");
    };
    state["caption"] = json!(caption);
    Ok(state)
}

pub async fn capture(ui: &UiAutomation, edge: &str) -> anyhow::Result<()> {
    let (style, mode, _) = selection();
    let prefix = format!("artifacts/native-select-placement-{style}-{mode}-{edge}");
    ui.wait_for_id("select").visible().await?;
    let control = ui.find_by_id("select").await?;
    control.focus().await?;
    let anchor = read(ui).await?["wrapper"]["box"].clone();
    let mut phases = Vec::new();
    let mut popup_bounds = Value::Null;
    for (phase, chord) in [
        ("open", "Alt+ArrowDown"),
        ("preview", "ArrowDown"),
        ("accepted", "Enter"),
    ] {
        let (key, modifiers) = parse_key(chord);
        ui.set_modifiers(modifiers).await?;
        ui.press_key(key).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let state = read_state(ui).await?;
        phases.push(
            json!({"phase":phase,"value":state["value"],"open":state["open"],
            "focused":state["focused"],"caption":state["caption"],"events":state["events"]}),
        );
        if phase == "open" {
            let semantics = ui.semantics_snapshot().await?;
            let popup = semantics
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::MenuListPopup && node.visible)
                .context("The open popup must have presented bounds")?;
            let b = popup.bounds;
            popup_bounds = json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
            ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
        }
    }

    let trigger = control
        .snapshot()
        .await?
        .bounds
        .center()
        .context("Trigger bounds")?;
    ui.click(trigger, MouseButton::Left).await?;
    ui.wait_for_id("c").visible().await?;
    let option = ui.find_by_id("c").await?.snapshot().await?;
    let hit = option.bounds.center().context("Option bounds")?;
    ui.move_mouse(hit).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let hover = read_state(ui).await?;
    assert_eq!(hover["open"], true);
    assert_eq!(hover["value"], "b");
    assert_eq!(hover["caption"], "Banana");
    assert_eq!(hover["events"].as_array().unwrap().len(), 2);
    ui.click(hit, MouseButton::Left).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let chosen = read_state(ui).await?;
    assert_eq!(chosen["value"], "c");
    assert_eq!(chosen["open"], false);
    assert_eq!(chosen["focused"], true);
    assert_eq!(chosen["events"].as_array().unwrap().len(), 4);

    let executable = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_vec_pretty(&json!({"style":style,"mode":mode,"edge":edge,
            "anchor":anchor,"popup":popup_bounds,"phases":phases,
            "pointer":{"hover":hover,"accepted":chosen},
            "executable":format!("{:x}",Sha256::digest(executable))}))?,
    )?;
    Ok(())
}
