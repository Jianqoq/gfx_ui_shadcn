//! Replay the pinned browser's press and drag sequence on a real DX12 window.
use super::scene::EVENTS;
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
};
use serde_json::{Value, json};
use std::time::Duration;

async fn check(ui: &UiAutomation, phase: &str, expected: &Value) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let open = ui.find_by_id("trigger").await?.snapshot().await?.expanded;
    let events = std::mem::take(&mut *EVENTS.lock().unwrap());
    let actual = json!({"open": open, "events": events});
    anyhow::ensure!(
        actual == *expected,
        "{phase} expected {expected}, got {actual}"
    );
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let reference: Value = serde_json::from_slice(&std::fs::read(
        "tests/fixtures/dropdown-press-browser.json",
    )?)?;
    let samples = &reference["samples"];
    let trigger = ui.wait_for_id("trigger").visible().await?;
    let bounds = trigger.snapshot().await?.bounds;
    let origin = bounds.center().unwrap();
    // An application can veto the opening proposal. Replaying it on the
    // following click would unexpectedly open the menu despite that veto.
    ui.mouse_down_at(origin, MouseButton::Left).await?;
    check(
        &ui,
        "vetoed press",
        &json!({"open": false, "events": ["root:true:trigger-press"]}),
    )
    .await?;
    ui.mouse_up(MouseButton::Left).await?;
    check(&ui, "vetoed release", &json!({"open": false, "events": []})).await?;
    for target in [
        "trigger",
        "quick",
        "grid",
        "alphabetical",
        "disabled",
        "group-label",
        "copy",
        "near",
        "outside",
    ] {
        trigger.hover().await?;
        EVENTS.lock().unwrap().clear();
        ui.mouse_down_at(origin, MouseButton::Left).await?;
        check(
            &ui,
            "held trigger",
            &json!({"open": true, "events": ["root:true:trigger-press"]}),
        )
        .await?;
        if target == "near" {
            ui.move_mouse((origin.0, bounds.y - 1.)).await?;
        } else if target != "trigger" {
            let id = if target == "quick" { "grid" } else { target };
            let row = ui.wait_for_id(id).visible().await?;
            if target != "quick" {
                std::thread::sleep(Duration::from_millis(220));
            }
            ui.move_mouse(row.snapshot().await?.bounds.center().unwrap())
                .await?;
        }
        ui.mouse_up(MouseButton::Left).await?;
        check(&ui, target, &samples[target]).await?;
        if target == "trigger" {
            ui.mouse_down_at(origin, MouseButton::Left).await?;
            check(&ui, "second press", &samples["toggle"]).await?;
            ui.mouse_up(MouseButton::Left).await?;
            check(&ui, "second release", &json!({"open": false, "events": []})).await?;
        } else if samples[target]["open"] == true {
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
        }
        ui.wait_for_id_absent("menu").await?;
    }
    // The child lives in its own positioned surface. The opening gesture still
    // belongs to this hierarchy when the mouse reaches a child command.
    EVENTS.lock().unwrap().clear();
    ui.mouse_down_at(origin, MouseButton::Left).await?;
    ui.wait_for_id("more").visible().await?.hover().await?;
    let export = ui.wait_for_id("export").visible().await?;
    std::thread::sleep(Duration::from_millis(220));
    export.hover().await?;
    ui.mouse_up(MouseButton::Left).await?;
    ui.wait_for_id_absent("menu").await?;
    let events = EVENTS.lock().unwrap();
    anyhow::ensure!(
        events.iter().filter(|e| *e == "export").count() == 1
            && events.iter().any(|e| e == "root:false:item-press"),
        "child command was not committed once: {events:?}"
    );
    Ok(())
}
