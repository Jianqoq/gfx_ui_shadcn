//! Native pointer/keyboard/clipboard evidence on actual Badge, Button, Link and Input hosts.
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
    // Focused editors deliberately keep blinking; completion does not require animation-idle.
    ui.render_frame().await?;
    Ok(())
}
fn assert_clipboard(expected: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        clipboard::get_text()?.replace("\r\n", "\n") == expected,
        "Native document clipboard differs from {expected:?}"
    );
    Ok(())
}
async fn drag_label(ui: &UiAutomation, id: &str, modifiers: ModifiersState) -> anyhow::Result<()> {
    let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
    ui.set_modifiers(modifiers).await?;
    let result = ui
        .drag(
            (b.x + 0.1, b.y + b.height / 2.),
            (b.x + b.width - 0.1, b.y + b.height / 2.),
            16,
        )
        .await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    result?;
    Ok(())
}
async fn no_copy(ui: &UiAutomation) -> anyhow::Result<()> {
    clipboard::set_text("selection-policy-sentinel")?;
    chord(ui, "c").await?;
    assert_clipboard("selection-policy-sentinel")
}

async fn compare_copy(ui: &UiAutomation, expected: &serde_json::Value) -> anyhow::Result<()> {
    let expected = expected
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Missing Chromium clipboard text"))?;
    if expected.is_empty() {
        return no_copy(ui).await;
    }
    chord(ui, "c").await?;
    assert_clipboard(expected)
}

async fn padding_badge(
    ui: &UiAutomation,
    case: &serde_json::Value,
    edges: [(f32, f32); 2],
    middle: (f32, f32),
) -> anyhow::Result<()> {
    for (index, (edge, point)) in ["left", "right"].into_iter().zip(edges).enumerate() {
        let expected = &case["padding"][index];
        anyhow::ensure!(expected["edge"] == edge);
        ui.invoke_command("selection.clear").await?;
        ui.click(point, MouseButton::Left).await?;
        compare_copy(ui, &expected["click"]).await?;
        ui.invoke_command("selection.clear").await?;
        ui.drag(point, middle, 12).await?;
        compare_copy(ui, &expected["drag"]).await?;
        if let Some(repeat) = expected.get("repeat") {
            ui.invoke_command("selection.clear").await?;
            ui.click(middle, MouseButton::Left).await?;
            ui.mouse_down_at(point, MouseButton::Left).await?;
            compare_copy(ui, &repeat["down"]).await?;
            ui.mouse_up_at(point, MouseButton::Left).await?;
            compare_copy(ui, &repeat["up"]).await?;
        }
    }
    Ok(())
}

async fn atomic_badge(ui: &UiAutomation, style: &str, mode: &str) -> anyhow::Result<()> {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/badge-selection-policy-browser.json"
    ))?;
    let cases = source["reports"]
        .as_array()
        .and_then(|reports| {
            reports
                .iter()
                .find(|p| p["style"] == style && p["mode"] == mode)
        })
        .and_then(|report| report["cases"].as_array())
        .ok_or_else(|| anyhow::anyhow!("Missing pinned Badge style/policy reference"))?;
    let source_case = |id: &str| {
        cases
            .iter()
            .find(|case| case["request"]["id"] == id)
            .ok_or_else(|| anyhow::anyhow!("Missing Badge policy case {id}"))
    };
    let atomic = source_case("span-all")?;

    ui.invoke_command("selection.first_all").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let b = ui.find_by_id("first-text").await?.snapshot().await?.bounds;
    let y = b.y + b.height / 2.;
    let left = (b.x + b.width * 0.31, y);
    let right = (b.x + b.width * 0.67, y);
    let root = ui.find_by_id("first").await?.snapshot().await?.bounds;
    anyhow::ensure!(root.x < b.x && root.x + root.width > b.x + b.width);
    let edges = [
        ((root.x + b.x) / 2., y),
        ((root.x + root.width + b.x + b.width) / 2., y),
    ];
    let middle = (b.x + b.width * 0.52, y);
    ui.invoke_command("selection.clear").await?;
    ui.click(left, MouseButton::Left).await?;
    compare_copy(ui, &atomic["clicked"]).await?;
    for (from, to, result) in [(left, right, "selected"), (right, left, "reverseSelected")] {
        ui.invoke_command("selection.clear").await?;
        ui.drag(from, to, 8).await?;
        compare_copy(ui, &atomic[result]).await?;
    }

    let repeat = &atomic["repeat"];
    ui.mouse_down_at(right, MouseButton::Left).await?;
    compare_copy(ui, &repeat["down"]).await?;
    ui.mouse_up_at(right, MouseButton::Left).await?;
    compare_copy(ui, &repeat["up"]).await?;
    ui.click(left, MouseButton::Left).await?;
    ui.mouse_down_at(right, MouseButton::Left).await?;
    ui.move_mouse((right.0 + 1., right.1)).await?;
    ui.mouse_up(MouseButton::Left).await?;
    compare_copy(ui, &repeat["moved"]).await?;

    ui.invoke_command("selection.clear").await?;
    ui.click(left, MouseButton::Left).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let shifted = ui.click(right, MouseButton::Left).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    shifted?;
    compare_copy(ui, &repeat["shifted"]).await?;
    padding_badge(ui, atomic, edges, middle).await?;

    ui.invoke_command("selection.first_default").await?;
    ui.invoke_command("selection.clear").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.click(left, MouseButton::Left).await?;
    no_copy(ui).await?;
    padding_badge(ui, source_case("span")?, edges, middle).await
}

async fn policies(ui: &UiAutomation, style: &str, mode: &str) -> anyhow::Result<()> {
    ui.invoke_command("selection.clear").await?;
    drag_label(ui, "button-text", ModifiersState::empty()).await?;
    no_copy(ui).await?;
    ui.invoke_command("selection.button_text").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    drag_label(ui, "button-text", ModifiersState::empty()).await?;
    chord(ui, "c").await?;
    assert_clipboard("Custom button")?;

    ui.invoke_command("selection.button_default").await?;
    ui.invoke_command("selection.clear").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    drag_label(ui, "button-text", ModifiersState::empty()).await?;
    no_copy(ui).await?;
    ui.invoke_command("selection.clear").await?;
    drag_label(ui, "link-text", ModifiersState::empty()).await?;
    no_copy(ui).await?;
    ui.invoke_command("selection.clear").await?;
    // Reach the link through real keyboard traversal so its visible focus outline is present.
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let back = ui.press_key(Key::Named(NamedKey::Tab)).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    back?;
    anyhow::ensure!(ui.find_by_id("link").await?.snapshot().await?.focused);
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    drag_label(ui, "link-text", ModifiersState::ALT).await?;
    chord(ui, "c").await?;
    assert_clipboard("Link")?;

    ui.invoke_command("selection.placeholder").await?;
    ui.invoke_command("selection.clear").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    drag_label(ui, "link-text", ModifiersState::empty()).await?;
    chord(ui, "c").await?;
    assert_clipboard("Link")?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-badge-selection-policy-{style}-{mode}.png"
    ))?;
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
    assert_clipboard("Verified\nPending")?;
    ui.drag(to, from, 16).await?;
    chord(&ui, "c").await?;
    assert_clipboard("Verified\nPending")?;
    ui.click(from, MouseButton::Left).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let shifted = ui.click(to, MouseButton::Left).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    shifted?;
    chord(&ui, "c").await?;
    assert_clipboard("Verified\nPending")?;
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
    assert_clipboard("Verified\nPending\nCustom button\nLink")?;
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        !snapshot.nodes.iter().any(|n| n.focused),
        "Document commands added focus"
    );
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-badge-selection-commands-{style}-{mode}.png"
    ))?;
    ui.find_by_id("editor").await?.click().await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    assert_clipboard("Editor value")?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    clipboard::set_text("selection-test-sentinel")?;
    chord(&ui, "c").await?;
    assert_clipboard("selection-test-sentinel")?;
    ui.click((365., 155.), MouseButton::Left).await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    assert_clipboard("Verified\nPending\nCustom button\nLink")?;
    ui.invoke_command("selection.clear").await?;
    clipboard::set_text("selection-test-sentinel")?;
    chord(&ui, "c").await?;
    assert_clipboard("selection-test-sentinel")?;
    atomic_badge(&ui, &style, &mode).await?;
    policies(&ui, &style, &mode).await?;
    ui.invoke_command("selection.rename").await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    assert_clipboard("Verified\nUpdated\nCustom button\nLink")?;
    std::fs::write(
        format!("artifacts/native-badge-selection-commands-{style}-{mode}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style":style,"mode":mode,
            "checks":["automatic document membership","forward primary drag","reverse primary drag",
                "Shift-click anchor","no label focus target","shared select all","shared clipboard copy",
                "input priority","disabled input claim","retained document selection","clear disables copy",
                "button default excludes pointer","button explicit text allows pointer",
                "cleared style preserves button host","link default requires Alt","link Alt selects text",
                "anchor placeholder selects text","prepared source update",
                "click selects authored atomic Badge","partial forward and reverse atomic Badge drags",
                "repeat release timing, move and Shift match Chromium",
                "ordinary and atomic horizontal padding clicks and drags",
                "removing All restores ordinary Badge selection"]
        }))?,
    )?;
    drop(restore);
    println!("Automatic native document selection verified for {style}/{mode}");
    Ok(())
}
