//! Exercise real native focus, dismissal and subtree lifetime, waiting on source completions.
#[path = "../support/popup_trigger.rs"]
mod popup_trigger;
use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, ModifiersState, NamedKey},
};
use popup_trigger::assert_trigger;
use std::time::Duration;
pub fn build(
    width: u32,
    style: &'static str,
    mode: &'static str,
    side: &'static str,
    suffix: &'static str,
) -> AutomationScenario {
    AutomationScenario::new("native-sheet").step("edge geometry and real focus/lifetime",move|ui|async move{
        ui.wait_for_id("trigger").visible().await?;
        assert_trigger(&ui.semantics_snapshot().await?, "trigger", None);
        ui.find_by_id("trigger").await?.click().await?;
        ui.wait_for_id("name").focused(true).await?;
        // Waiting for the actual 200ms lifecycle avoids both a blinking-caret idle wait and
        // clicking a target whose transform is still moving after reopening.
        ui.wait_for_id("completion").value("open").await?;
        ui.move_mouse((width as f32-10.0,710.0)).await?;
        ui.render_frame().await?;
        let snapshot=ui.semantics_snapshot().await?;
        assert!(snapshot.unique_node_by_automation_id("trigger").is_none());
        let first=snapshot.unique_node_by_automation_id("name").unwrap().id;
        let prefix=format!("artifacts/native-sheets-{style}-{mode}-{side}{suffix}");
        let mut metrics=super::capture::metrics(&snapshot);
        let close=snapshot.nodes.iter().find(|n|n.name.as_deref()==Some("Close")).unwrap();let b=close.bounds;
        metrics.push(serde_json::json!({"id":"sheet-close","box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}));
        std::fs::write(format!("{prefix}.json"),serde_json::to_string_pretty(&metrics)?)?;
        ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
        for _ in 0..4 {ui.press_key(Key::Named(NamedKey::Tab)).await?;}
        ui.wait_for_id("name").focused(true).await?;
        ui.set_modifiers(ModifiersState::CONTROL).await?;
        ui.press_key(Key::Character("a".to_owned())).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.type_text("Grace Hopper").await?;
        ui.wait_for_id("name").value("Grace Hopper").await?;
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        ui.wait_for_id("trigger").focused(true).await?;
        assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("name").is_none());
        ui.find_by_id("trigger").await?.click().await?;
        ui.wait_for_id("name").value("Ada Lovelace").await?;
        ui.wait_for_id("completion").value("open").await?;
        let reopened=ui.semantics_snapshot().await?;
        assert_ne!(reopened.unique_node_by_automation_id("name").unwrap().id,first);
        ui.find_by_id("cancel").await?.click().await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        ui.wait_for_id("trigger").focused(true).await?;
        ui.wait_for_id("events").value("true:trigger-press;false:escape-key;true:trigger-press;false:close-press;").await?;
        assert_trigger(&ui.semantics_snapshot().await?, "trigger", None);
        Ok(())
    })
}
