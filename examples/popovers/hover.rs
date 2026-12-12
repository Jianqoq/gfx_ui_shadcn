use gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep;
use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, NamedKey},
    semantics::{AutomationSnapshot, AutomationValue},
};
use std::time::Duration;
fn text<'a>(snapshot: &'a AutomationSnapshot, id: &'a str) -> Option<&'a str> {
    snapshot
        .unique_node_by_automation_id(id)
        .and_then(|n| match &n.value {
            Some(AutomationValue::Text(value)) => Some(value.as_str()),
            _ => None,
        })
}
pub fn build(prefix: String, name: String) -> AutomationScenario {
    AutomationScenario::new("native-popover-hover").step("same hover/rest/click/focus sequence as official Base",move|ui| {
  let prefix=prefix.clone();let name=name.clone();async move {
   ui.wait_for_id("outside").visible().await?;ui.find_by_id("outside").await?.focus().await?;ui.move_mouse((158.0,96.0)).await?;
   if name=="rest-and-corridor" {
    sleep(Duration::from_millis(100)).await;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_none());
    ui.move_mouse((178.0,96.0)).await?;sleep(Duration::from_millis(210)).await;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_none());
   }
   if name=="hover-controlled"||name=="hover-disabled" {
    sleep(Duration::from_millis(160)).await;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_none());
   }else {
    ui.wait_for_id("phase").value("open").await?;ui.wait_for_id("outside").focused(true).await?;
    match name.as_str() {
     "rest-and-corridor"=>{ui.move_mouse((178.0,150.0)).await?;sleep(Duration::from_millis(100)).await;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_some());ui.move_mouse((950.0,700.0)).await?;ui.wait_for_id("phase").value("closed").await?;},
     "close-delay"=>{ui.move_mouse((950.0,700.0)).await?;sleep(Duration::from_millis(45)).await;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_some());ui.wait_for_id("phase").value("closed").await?;},
     "fast-click-sticks"=>{ui.find_by_id("trigger").await?.click().await?;ui.wait_for_id("action").focused(true).await?;ui.move_mouse((950.0,700.0)).await?;sleep(Duration::from_millis(80)).await;assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_some());ui.find_by_id("trigger").await?.click().await?;ui.wait_for_id("phase").value("closed").await?;ui.wait_for_id("trigger").focused(true).await?;},
     "patient-click-closes"=>{sleep(Duration::from_millis(550)).await;ui.find_by_id("trigger").await?.click().await?;ui.wait_for_id("phase").value("closed").await?;ui.wait_for_id("trigger").focused(true).await?;},
     "hover-switch-and-escape"=>{let first=ui.semantics_snapshot().await?.unique_node_by_automation_id("content").unwrap().id;ui.move_mouse((750.0,576.0)).await?;ui.wait_for_id("second").expanded(true).await?;assert_eq!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").unwrap().id,first);ui.press_key(Key::Named(NamedKey::Escape)).await?;ui.wait_for_id("phase").value("closed").await?;ui.wait_for_id("outside").focused(true).await?;},
     "hover-veto" | "hover-modal" => {
      ui.move_mouse((950.0,700.0)).await?;
      // A busy renderer may still be exiting after 160 ms. Observe the actual request
      // and completion so an absent request cannot pass as a veto.
      ui.wait_for_id("events").value("true:trigger-hover;false:trigger-hover;").await?;
      if name == "hover-modal" {
       ui.wait_for_id("phase").value("closed").await?;
      }
      ui.wait_until_idle(Duration::from_secs(3)).await?;
      assert_eq!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_some(),name=="hover-veto");
     },
     _=>anyhow::bail!("unknown hover acceptance case: {name}")
    }
   }
   let snapshot=ui.semantics_snapshot().await?;let focused=snapshot.nodes.iter().find(|n|n.focused).and_then(|n|n.automation_id.as_deref());
   std::fs::write(format!("{prefix}-{name}.json"),serde_json::to_string_pretty(&serde_json::json!({"name":name,"events":text(&snapshot,"events"),"open":snapshot.unique_node_by_automation_id("content").is_some(),"counter":text(&snapshot,"counter"),"complete":text(&snapshot,"complete"),"focused":focused}))?)?;Ok(())
  }
 })
}
