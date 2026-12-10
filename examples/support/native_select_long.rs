//! Exercise long popup layout and native scroll-rail input in an actual window.
use super::*;
use anyhow::Context;
use gfx_ui::{
    build::Widget,
    layout::StyleExt,
    prelude::{absolute, px},
    semantics::SemanticRole,
    text::TextStyle,
};
use gfx_ui_shadcn::native_select::NativeSelect;

pub const VIEWPORT: (u32, u32) = (760, 900);

pub fn font() -> anyhow::Result<Option<f32>> {
    let Ok(value) = std::env::var("SHADCN_NATIVE_LONG_FONT") else {
        return Ok(None);
    };
    let font: f32 = value.parse()?;
    anyhow::ensure!(
        font.is_finite() && font > 0.,
        "Invalid test picker font size"
    );
    Ok(Some(font))
}

pub fn case(original: &Value) -> Value {
    let mut spec = original.clone();
    spec["defaultValue"] = json!("a");
    let options = spec["nodes"].as_array_mut().expect("default options");
    for index in 3..40 {
        options.push(
            json!({"id":format!("row-{index}"),"value":index.to_string(),
            "text":format!("Option {:02}", index + 1)}),
        );
    }
    spec
}

fn horizontal() -> anyhow::Result<&'static str> {
    match std::env::var("SHADCN_NATIVE_LONG_ANCHOR").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("natural") => Ok("natural"),
        Ok("left") => Ok("left"),
        Ok("wide") => Ok("wide"),
        other => anyhow::bail!("Unknown long-picker anchor {other:?}"),
    }
}

pub fn place(select: &mut NativeSelect) -> anyhow::Result<()> {
    let position = horizontal()?;
    select
        .position(absolute())
        .inset_left(px(if position == "left" { 8. } else { 24. }))
        .inset_top(px(24.));
    if position == "wide" {
        select.width(px(204.));
    }
    Ok(())
}

pub fn set_font(ctx: &mut BuildContext, select: &NativeSelect, font: f32) -> anyhow::Result<()> {
    ctx.provide_text_style(
        select.id(),
        TextStyle {
            font_size: Some(font),
            ..Default::default()
        },
    )?;
    Ok(())
}

pub async fn capture(ui: &UiAutomation, font: f32) -> anyhow::Result<()> {
    let (style, mode, case) = selection();
    let rtl = case == "rtl";
    let direction = if rtl { "rtl" } else { "ltr" };
    let horizontal = horizontal()?;
    let flow = if rtl { "-rtl" } else { "" };
    let position = if horizontal == "natural" {
        String::new()
    } else {
        format!("-{horizontal}")
    };
    let prefix = format!("artifacts/native-select-long-{style}-{mode}-{font}{flow}{position}");
    ui.wait_for_id("select").visible().await?;
    let control = ui.find_by_id("select").await?;
    control.focus().await?;
    let anchor = read(ui).await?["wrapper"]["box"].clone();
    let mut phases = Vec::new();
    let mut popup_bounds = None;
    for (phase, chord) in [
        ("open", "Alt+ArrowDown"),
        ("end", "End"),
        ("accepted", "Enter"),
    ] {
        let (key, modifiers) = parse_key(chord);
        ui.set_modifiers(modifiers).await?;
        ui.press_key(key).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let state = read(ui).await?;
        let Some(AutomationValue::Text(caption)) = control.snapshot().await?.value else {
            anyhow::bail!("Missing long-picker caption");
        };
        phases.push(
            json!({"phase":phase,"value":state["value"],"open":state["open"],
            "focused":state["focused"],"caption":caption,"events":state["events"]}),
        );
        if phase == "open" {
            let semantics = ui.semantics_snapshot().await?;
            let popup = semantics
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::MenuListPopup && node.visible)
                .context("Missing long-picker presentation bounds")?;
            popup_bounds = Some(popup.bounds);
        }
        if phase != "accepted" {
            ui.screenshot_full()
                .await?
                .save(format!("{prefix}-{phase}.png"))?;
        }
    }

    let bounds = popup_bounds.context("Missing captured popup bounds")?;
    let (key, modifiers) = parse_key("Alt+ArrowDown");
    ui.set_modifiers(modifiers).await?;
    ui.press_key(key).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    let middle = ui.find_by_id("row-25").await?;
    let initial = middle.snapshot().await?.bounds.y;
    // The selected final option puts the thumb at the lower end of the rail.
    let rail_x = if rtl {
        bounds.x + 8.5
    } else {
        bounds.x + bounds.width - 8.5
    };
    let start = (rail_x, bounds.y + bounds.height * 0.75);
    ui.drag(start, (start.0, start.1 - 75.), 12).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let moved = middle.snapshot().await?.bounds.y;
    let after = read(ui).await?;
    anyhow::ensure!(
        moved > initial + 45.,
        "The native thumb drag did not scroll the list"
    );
    assert_eq!(after["value"], "39");
    assert_eq!(after["open"], true);
    assert_eq!(after["focused"], true);
    assert_eq!(after["events"].as_array().unwrap().len(), 2);

    let executable = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_vec_pretty(
            &json!({"style":style,"mode":mode,"font":font,"direction":direction,"horizontal":horizontal,
            "anchor":anchor, "popup":{"x":bounds.x,"y":bounds.y,"width":bounds.width,"height":bounds.height},
            "phases":phases,"drag_displacement":moved-initial,
            "executable":format!("{:x}",Sha256::digest(executable))}),
        )?,
    )?;
    Ok(())
}
