use gfx_ui_shadcn::gfx_ui::semantics::{AutomationSnapshot, SemanticPopup};

pub fn assert_trigger(snapshot: &AutomationSnapshot, name: &str, popup: Option<&str>) {
    let trigger = snapshot.unique_node_by_automation_id(name).unwrap();
    assert_eq!(trigger.has_popup, Some(SemanticPopup::Dialog), "{name}");
    assert_eq!(trigger.expanded, Some(popup.is_some()), "{name}");
    if let Some(popup) = popup {
        let target = snapshot.unique_node_by_automation_id(popup).unwrap();
        assert_eq!(trigger.controls, [target.id], "{name}");
    } else {
        assert!(trigger.controls.is_empty(), "{name}");
    }
}
