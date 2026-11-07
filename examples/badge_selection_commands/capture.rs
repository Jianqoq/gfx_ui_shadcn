//! Native pointer, keyboard and real clipboard checks; no synthetic selection assignment.
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    clipboard,
    input::{Key, ModifiersState, MouseButton, NamedKey},
};
use std::time::Duration;

struct ClipboardRestore(String);
impl Drop for ClipboardRestore {
    fn drop(&mut self) {
        let _ = clipboard::set_text(self.0.as_str());
    }
}
async fn chord(ui: &UiAutomation, character: &str) -> anyhow::Result<()> {
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    let result = ui.press_key(Key::Character(character.into())).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    result?;
    // A focused editor intentionally keeps blinking; command completion is not animation-idle.
    ui.render_frame().await?;
    Ok(())
}
fn assert_document_clipboard() -> anyhow::Result<()> {
    anyhow::ensure!(clipboard::get_text()?.replace("\r\n", "\n") == "Verified\nPending");
    Ok(())
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let restore = ClipboardRestore(clipboard::get_text()?);
    let (style, mode, _) = crate::scene::appearance();
    ui.wait_for_id("editor").visible().await?;
    ui.click((365., 155.), MouseButton::Left).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let before = ui.semantics_snapshot().await?;
    anyhow::ensure!(!before.nodes.iter().any(|n| n.focused));
    for id in ["first", "second", "first-text", "second-text"] {
        let node = before.unique_node_by_automation_id(id).unwrap();
        anyhow::ensure!(!node.focusable && !node.invokable);
    }
    let first = ui.find_by_id("first-text").await?.snapshot().await?.bounds;
    let second = ui.find_by_id("second-text").await?.snapshot().await?.bounds;
    let from = (first.x + 0.1, first.y + first.height / 2.);
    let to = (second.x + second.width - 0.1, second.y + second.height / 2.);
    ui.drag(from, to, 16).await?;
    chord(&ui, "c").await?;
    assert_document_clipboard()?;
    ui.drag(to, from, 16).await?;
    chord(&ui, "c").await?;
    assert_document_clipboard()?;
    ui.click(from, MouseButton::Left).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let shifted = ui.click(to, MouseButton::Left).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    shifted?;
    chord(&ui, "c").await?;
    assert_document_clipboard()?;
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        !snapshot.nodes.iter().any(|n| n.focused),
        "Text drag acquired focus"
    );
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-badge-selection-drag-{style}-{mode}.png"
    ))?;

    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    assert_document_clipboard()?;
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        !snapshot.nodes.iter().any(|n| n.focused),
        "Document commands introduced a text focus owner"
    );
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-badge-selection-commands-{style}-{mode}.png"
    ))?;
    ui.find_by_id("editor").await?.click().await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    anyhow::ensure!(
        clipboard::get_text()? == "Editor value",
        "Document fallback preempted the native input"
    );
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    clipboard::set_text("selection-test-sentinel")?;
    chord(&ui, "c").await?;
    anyhow::ensure!(
        clipboard::get_text()? == "selection-test-sentinel",
        "Empty input copied the older document selection"
    );
    ui.click((365., 155.), MouseButton::Left).await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    assert_document_clipboard()?;
    ui.invoke_command("selection.clear").await?;
    clipboard::set_text("selection-test-sentinel")?;
    chord(&ui, "c").await?;
    anyhow::ensure!(
        clipboard::get_text()? == "selection-test-sentinel",
        "A cleared group kept Copy enabled"
    );
    std::fs::write(
        format!("artifacts/native-badge-selection-commands-{style}-{mode}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style":style,"mode":mode,
            "checks":["forward primary drag","reverse primary drag","Shift-click anchor",
                "no label focus target","shared select all","shared clipboard copy",
                "input priority","disabled input claim","retained document selection","clear disables copy"]
        }))?,
    )?;
    drop(restore);
    println!("Native pointer and input selection verified for {style}/{mode}");
    Ok(())
}
