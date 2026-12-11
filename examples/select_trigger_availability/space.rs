//! Physical key phases and native pressed paint, compared with the pinned browser.
use super::{expanded, focused, snapshot};
use gfx_ui_shadcn::{
    gfx_ui::{
        Color,
        automation::UiAutomation,
        input::{Key, KeyInput, ModifiersState, NamedKey},
    },
    select::{ControlColors, SelectTriggerStyle, SelectTriggerVisualState},
    theme::Tokens,
};
use serde_json::Value;
use std::time::Duration;

pub(super) struct PressPaint;

pub(super) async fn verify_enter_modifiers(ui: &UiAutomation, native: bool) -> anyhow::Result<()> {
    let key = KeyInput::pressed(Key::Named(NamedKey::Enter));
    for (modifiers, browser_native_opens) in super::enter_modifiers::CASES {
        ui.find_by_id("before").await?.focus().await?;
        ui.invoke_command("reset").await?;
        ui.find_by_id("subject").await?.focus().await?;
        snapshot(ui).await?;
        ui.set_modifiers(modifiers).await?;
        ui.key(key.clone()).await?;
        let down = snapshot(ui).await?;
        ui.key(key.released_version()).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        let up = snapshot(ui).await?;

        let opens = !native || browser_native_opens;
        anyhow::ensure!(
            expanded(&down) == opens && expanded(&up) == opens,
            "Enter with {modifiers:?} on native={native}: expected expanded={opens} on both phases, got {}/{}",
            expanded(&down),
            expanded(&up),
        );
        if !opens {
            anyhow::ensure!(
                focused(&down) == "subject" && focused(&up) == "subject",
                "Enter with {modifiers:?} moved focus on a native trigger",
            );
        }
    }
    println!("SelectTrigger Enter modifier cases passed for native={native}");
    Ok(())
}

impl SelectTriggerStyle for PressPaint {
    fn colors(
        &self,
        _: Tokens,
        state: SelectTriggerVisualState,
        mut base: ControlColors,
    ) -> ControlColors {
        if state.pressed {
            base.background = Color::rgb(255, 0, 255);
        }
        base
    }
}

pub(super) async fn verify(ui: &UiAutomation, report: &Value) -> anyhow::Result<()> {
    let native = report["native"].as_bool().unwrap();
    let mode = report["mode"].as_str().unwrap();
    let style = report["style"].as_str().unwrap();
    ui.wait_for_id("subject").visible().await?;
    let bounds = snapshot(ui)
        .await?
        .unique_node_by_automation_id("subject")
        .unwrap()
        .bounds;
    let fill = (
        (bounds.x + 5.).round() as u32,
        (bounds.y + bounds.height / 2.).round() as u32,
        1,
        1,
    );
    ui.move_mouse((470., 150.)).await?;
    for expected in report["phases"].as_array().unwrap() {
        let name = expected["name"].as_str().unwrap();
        let starts_outside = matches!(
            name,
            "transfer" | "transfer-repeat" | "typing-transfer-repeat"
        );
        let returns_to_trigger = matches!(name, "blur-return" | "blur-return-repeat");
        ui.find_by_id("before").await?.focus().await?;
        ui.invoke_command("reset").await?;
        snapshot(ui).await?;
        if name == "disabled-held" {
            ui.invoke_command("disable").await?;
            snapshot(ui).await?;
        }
        if !starts_outside && (name != "disabled-held" || !native) {
            ui.find_by_id("subject").await?.focus().await?;
        }
        if name == "readonly" {
            ui.invoke_command("readonly").await?;
        }
        snapshot(ui).await?;
        let resting = ui.screenshot_logical(fill).await?;
        if matches!(name, "typing" | "typing-timeout-repeat") {
            typeahead(ui, false).await?;
        }
        let key = KeyInput::pressed(Key::Named(if name == "enter" {
            NamedKey::Enter
        } else {
            NamedKey::Space
        }));
        ui.key(key.clone()).await?;
        if name == "hold" {
            assert!(!expanded(&snapshot(ui).await?), "Space before repeat");
            let mut repeat = key.clone();
            repeat.repeat = true;
            ui.key(repeat).await?;
        }
        let down = snapshot(ui).await?;
        assert_eq!(
            expanded(&down),
            expected["down"],
            "{style}/{mode}/{native}/{name} down"
        );
        let painted = ui.screenshot_logical(fill).await?;
        assert_eq!(
            painted.rgba8() != resting.rgba8(),
            expected["active"],
            "{style}/{mode}/{native}/{name} :active paint"
        );

        if starts_outside || returns_to_trigger {
            if returns_to_trigger {
                ui.find_by_id("before").await?.focus().await?;
            }
            ui.find_by_id("subject").await?.focus().await?;
        }
        if matches!(name, "typing-transfer-repeat" | "typing-after-press") {
            typeahead(ui, name == "typing-after-press").await?;
        }
        if name == "typing-timeout-repeat" {
            std::thread::sleep(Duration::from_millis(820));
        }
        if let Some(repeated) = expected.get("repeated") {
            ui.key(key.clone().repeat(true)).await?;
            let state = snapshot(ui).await?;
            assert_eq!(
                expanded(&state),
                repeated["expanded"],
                "{style}/{mode}/{native}/{name} repeat"
            );
            let painted = ui.screenshot_logical(fill).await?;
            assert_eq!(
                painted.rgba8() != resting.rgba8(),
                repeated["active"],
                "{style}/{mode}/{native}/{name} repeated :active paint"
            );
        }
        if name == "disable" || name == "disable-enable" {
            ui.invoke_command("disable").await?;
            snapshot(ui).await?;
        }
        if name == "disable-enable" || name == "disabled-held" {
            ui.invoke_command("enable").await?;
            snapshot(ui).await?;
            ui.find_by_id("subject").await?.focus().await?;
        }
        ui.key(key.released_version()).await?;
        assert_eq!(
            expanded(&snapshot(ui).await?),
            expected["up"],
            "{style}/{mode}/{native}/{name} up"
        );
    }
    if native {
        ui.find_by_id("before").await?.focus().await?;
        ui.invoke_command("reset").await?;
        ui.find_by_id("subject").await?.focus().await?;
        snapshot(ui).await?;
        let resting = ui.screenshot_logical(fill).await?;
        let key = KeyInput::pressed(Key::Named(NamedKey::Space));
        ui.key(key.clone()).await?;
        snapshot(ui).await?;
        let pressed = ui.screenshot_logical(fill).await?;
        assert_ne!(pressed.rgba8(), resting.rgba8());
        ui.reset_input().await?;
        snapshot(ui).await?;
        let canceled = ui.screenshot_logical(fill).await?;
        assert_eq!(
            canceled.rgba8(),
            resting.rgba8(),
            "input cancellation clears Space paint"
        );
        ui.key(key.released_version()).await?;
        assert!(
            !expanded(&snapshot(ui).await?),
            "canceled Space must not open"
        );
    }
    println!("SelectTrigger keys verified for {style}/{mode}/native={native}");
    Ok(())
}

async fn typeahead(ui: &UiAutomation, after_initial_space: bool) -> anyhow::Result<()> {
    ui.press_key(Key::Character("g".into())).await?;
    if after_initial_space {
        ui.press_key(Key::Character("g".into())).await?;
    }
    ui.wait_for_id("subject").value("Green Apple").await?;
    Ok(())
}
