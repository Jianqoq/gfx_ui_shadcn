#[path = "../support/popup_trigger.rs"]
mod popup_trigger;
use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationSnapshot,
};
use popup_trigger::assert_trigger;
pub(super) fn value<'a>(snapshot: &'a AutomationSnapshot, id: &'a str) -> Option<&'a str> {
    snapshot
        .unique_node_by_automation_id(id)
        .and_then(|n| match &n.value {
            Some(gfx_ui_shadcn::gfx_ui::semantics::AutomationValue::Text(value)) => {
                Some(value.as_str())
            }
            _ => None,
        })
}
pub fn build(prefix: String, kind: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-popover").step("pinned source focus, placement and outside click",move|ui|{let prefix=prefix.clone();async move {
  ui.wait_for_id("trigger").visible().await?;
  let closed = ui.semantics_snapshot().await?;
  assert_trigger(&closed, "trigger", None);
  assert_trigger(&closed, "second", None);
  ui.find_by_id("trigger").await?.click().await?;
  if kind=="controlled" {ui.wait_for_id("events").value("true:trigger-press;").await?;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_none());}
  else {
   ui.wait_for_id("phase").value("open").await?;ui.wait_for_id("action").focused(true).await?;
   let first=ui.semantics_snapshot().await?;let identity=first.unique_node_by_automation_id("content").unwrap().id;
   // The pinned Popover without a Close part keeps its trigger in the focus domain,
   // including when its modal setting consumes an outside click.
   assert_trigger(&first, "trigger", Some("content"));
   assert_trigger(&first, "second", None);
   std::fs::write(format!("{prefix}.json"),serde_json::to_string_pretty(&super::super::capture::metrics(&first))?)?;
   // Match the browser's pointer position so the trigger isn't captured mid-hover.
   ui.move_mouse((950.0,700.0)).await?;
   ui.wait_until_idle(std::time::Duration::from_secs(3)).await?;
   ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
   if kind=="modal" {ui.mouse_down_at((550.0,96.0),MouseButton::Left).await?;ui.mouse_up_at((550.0,96.0),MouseButton::Left).await?;ui.wait_for_id("phase").value("closed").await?;ui.wait_for_id("counter").value("0").await?; ui.find_by_id("trigger").await?.click().await?; ui.wait_for_id("phase").value("open").await?; ui.find_by_id("trigger").await?.click().await?; ui.wait_for_id("phase").value("closed").await?;}
   else {
    ui.find_by_id("outside").await?.click().await?;ui.wait_for_id("counter").value("1").await?;
    if kind=="veto" {assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_some());}
    else {
     ui.wait_for_id("phase").value("closed").await?;
     ui.find_by_id("trigger").await?.click().await?;ui.wait_for_id("phase").value("open").await?;
     let reopened=ui.semantics_snapshot().await?.unique_node_by_automation_id("content").unwrap().id;assert_ne!(identity,reopened);
     ui.find_by_id("second").await?.click().await?;ui.wait_for_id("second").expanded(true).await?;
     let switched=ui.semantics_snapshot().await?;assert_eq!(switched.unique_node_by_automation_id("content").unwrap().id,reopened);
     assert_trigger(&switched, "trigger", None);
     assert_trigger(&switched, "second", Some("content"));
     std::fs::write(format!("{prefix}-switched.json"),serde_json::to_string_pretty(&super::super::capture::metrics(&switched))?)?;
     ui.press_key(Key::Named(NamedKey::Escape)).await?;ui.wait_for_id("phase").value("closed").await?;ui.wait_for_id("second").focused(true).await?;
    }
   }
  }
  let final_state=ui.semantics_snapshot().await?;
  if kind != "veto" {
   assert_trigger(&final_state, "trigger", None);
   assert_trigger(&final_state, "second", None);
  }
  std::fs::write(format!("{prefix}-state.json"),serde_json::to_string_pretty(&serde_json::json!({"kind":kind,"events":value(&final_state,"events"),"counter":value(&final_state,"counter"),"open":final_state.unique_node_by_automation_id("content").is_some()}))?)?;
  Ok(())
 }})
}
