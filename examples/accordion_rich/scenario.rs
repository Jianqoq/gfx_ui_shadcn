use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationSnapshot, SemanticRole},
};
use std::time::Duration;
fn boxes(snapshot: &AutomationSnapshot) -> Vec<serde_json::Value> {
    let mut boxes = super::capture::metrics(snapshot);
    for node in &snapshot.nodes {
        let id = match node.url.as_deref() {
            Some("#guide") => Some("guide"),
            Some("#orders") => Some("orders"),
            _ if node.name.as_deref() == Some("the placeholder") => Some("placeholder"),
            _ => None,
        };
        if let Some(id) = id {
            let b = node.bounds;
            boxes.push(serde_json::json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}));
        }
    }
    boxes
}
async fn capture(
    ui: &UiAutomation,
    prefix: &str,
    phase: &str,
) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/{prefix}-{phase}.png"))?;
    Ok(serde_json::json!({"phase":phase,"boxes":boxes(&snapshot)}))
}
pub fn acceptance() -> AutomationScenario {
    AutomationScenario::new("native-accordion-rich").step("typed rich content, native navigation, caption activation and body retention",|ui|async move{
        let(style,mode)=super::fixture::profile();
        let style=if style==gfx_ui_shadcn::style::Style::Vega{"vega"}else{"nova"};
        let mode=if mode==gfx_ui_shadcn::theme::Mode::Dark{"dark"}else{"light"};
        let prefix=format!("native-accordion-rich-{style}-{mode}");
        std::fs::create_dir_all("artifacts")?;
        ui.wait_for_id("editor").value("Fresh value").await?;
        ui.move_mouse((750.,640.)).await?;
        let mut states=vec![capture(&ui,&prefix,"initial").await?];
        let mut guide=None;
        for link in ui.find_all_by_role(SemanticRole::Link).await?{
            if link.snapshot().await?.url.as_deref()==Some("#guide"){guide=Some(link);break;}
        }
        let guide=guide.ok_or_else(||anyhow::anyhow!("missing native wrapped guide link"))?;
        let initial=guide.snapshot().await?;let b=initial.bounds;
        assert!(b.height>25.,"fixture must exercise a wrapped native anchor");
        ui.move_mouse((b.x+8.,b.y+b.height-7.)).await?;
        states.push(capture(&ui,&prefix,"hover").await?);
        guide.focus().await?;ui.move_mouse((750.,640.)).await?;
        ui.press_key(Key::Named(NamedKey::Space)).await?;
        ui.wait_for_id("status").value("Retention off · 0 navigations").await?;
        ui.press_key(Key::Named(NamedKey::Enter)).await?;
        ui.wait_for_id("status").value("Retention off · 1 navigations").await?;
        states.push(capture(&ui,&prefix,"focus").await?);
        assert_eq!(guide.snapshot().await?.id, initial.id, "hover/focus recreated an inline anchor");
        ui.find_by_id("editor").await?.set_value("Changed value").await?;
        let trigger=ui.find_by_id("trigger").await?;
        let b=trigger.snapshot().await?.bounds;
        ui.click((b.x+32.,b.y+b.height/2.),MouseButton::Left).await?;
        ui.wait_for_id("trigger").focused(true).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("editor").is_none(),"default close retained an old editor");
        states.push(capture(&ui,&prefix,"closed").await?);
        ui.press_key(Key::Named(NamedKey::Space)).await?;
        ui.wait_for_id("editor").value("Fresh value").await?;
        ui.move_mouse((750.,640.)).await?;
        states.push(capture(&ui,&prefix,"reopened").await?);
        let fresh=ui.semantics_snapshot().await?.nodes.iter().find(|n|n.url.as_deref()==Some("#guide")).unwrap().id;
        assert_ne!(fresh,initial.id,"default reopen reused the old inline anchor");
        ui.find_by_id("keep").await?.click().await?;
        ui.find_by_id("editor").await?.set_value("Retained value").await?;
        trigger.click().await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("editor").is_none(),"closed retained body leaked visible semantics");
        trigger.click().await?;
        ui.wait_for_id("editor").value("Retained value").await?;
        ui.move_mouse((750.,640.)).await?;
        states.push(capture(&ui,&prefix,"retained").await?);
        let retained=ui.semantics_snapshot().await?.nodes.iter().find(|n|n.url.as_deref()==Some("#guide")).unwrap().id;
        assert_eq!(retained,fresh,"retained reopen remounted its inline body");
        let evidence=serde_json::json!({"states":states,"steps":["Enter:guide","caption:close-and-focus","Space:reopen-fresh","retention:preserve-input"]});
        std::fs::write(format!("artifacts/{prefix}.json"),serde_json::to_string_pretty(&evidence)?)?;
        Ok(())
    })
}
