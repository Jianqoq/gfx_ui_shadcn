use gfx_ui_shadcn::gfx_ui::{
    automation::{Screenshot, UiAutomation},
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    read_current_frame(ui).await
}

async fn read_current_frame(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("attachment.read").await?;
    let s = ui.semantics_snapshot().await?;
    let n = s
        .unique_node_by_automation_id("attachment-case")
        .ok_or_else(|| anyhow::anyhow!("Missing Attachment readout"))?;
    let Some(AutomationValue::Text(v)) = &n.value else {
        anyhow::bail!("Missing Attachment state")
    };
    Ok(serde_json::from_str(v)?)
}
fn scroll_offset(readout: &Value) -> f64 {
    let boxes = readout["boxes"].as_array().expect("Attachment boxes");
    let x = |id| {
        boxes
            .iter()
            .find(|b| b["name"] == id)
            .expect("Attachment geometry")["x"]
            .as_f64()
            .expect("Attachment x")
    };
    x("group") - x("group-one")
}

async fn verify_wheel_snap(ui: &UiAutomation) -> anyhow::Result<Vec<f64>> {
    ui.invoke_command("attachment.reset").await?;
    let initial = read(ui).await?;
    anyhow::ensure!(
        scroll_offset(&initial) == 0.,
        "Attachment group did not start at zero"
    );
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = snapshot
        .unique_node_by_automation_id("group")
        .ok_or_else(|| anyhow::anyhow!("Missing Attachment group"))?
        .bounds;
    ui.move_mouse((bounds.x + 40., bounds.y + bounds.height / 2.))
        .await?;
    let mut offsets = Vec::new();
    for (delta, expected) in [
        (40., 0.),
        (40., 0.),
        (40., 0.),
        (-40., 0.),
        (-40., 0.),
        (-40., 0.),
        (230., 272.),
        (800., 476.),
        (-20., 476.),
    ] {
        ui.scroll(-delta / 40., 0.).await?;
        let actual = scroll_offset(&read(ui).await?);
        anyhow::ensure!(
            (actual - expected).abs() < 0.07,
            "Attachment wheel {delta}px settled to {actual}px, expected {expected}px"
        );
        offsets.push(actual);
    }
    Ok(offsets)
}

fn outline_pixels(image: &Screenshot, bounds: [f32; 4]) -> [[u8; 3]; 8] {
    let [x, y, width, height] = bounds;
    let scale = image.width() as f32 / 900.;
    let x_midpoint = x + width / 2.0;
    [
        (x_midpoint, y - 0.5),
        (x_midpoint, y + 0.5),
        (x_midpoint, y + 1.5),
        (x_midpoint, y + height - 0.5),
        (x_midpoint, y + height + 0.5),
        (x + 0.5, y + 8.5),
        (x + 15.5, y + 0.5),
        (x + width - 2.5, y + 0.5),
    ]
    .map(|(x, y)| {
        let at = ((y * scale) as usize * image.width() as usize + (x * scale) as usize) * 4;
        image.rgba8()[at..at + 3].try_into().unwrap()
    })
}

async fn verify_ready_image_cover(ui: &UiAutomation) -> anyhow::Result<()> {
    let view = ui.semantics_snapshot().await?;
    let media = view
        .unique_node_by_automation_id("image-media")
        .ok_or_else(|| anyhow::anyhow!("Missing image media"))?;
    let b = media.bounds;
    let image = ui
        .screenshot_logical((
            b.x.round() as u32,
            b.y.round() as u32,
            b.width.round() as u32,
            b.height.round() as u32,
        ))
        .await?;
    for x in [1, 2, 3].map(|x| image.width() * x / 4) {
        for y in [1, 2, 3].map(|y| image.height() * y / 4) {
            let offset = (y * image.width() + x) as usize * 4;
            let pixel = &image.rgba8()[offset..offset + 4];
            anyhow::ensure!(
                pixel == [37, 99, 235, 255],
                "Decoded image crop at {x},{y}: {pixel:?}"
            );
        }
    }
    Ok(())
}

async fn verify_viewport_keyboard(ui: &UiAutomation) -> anyhow::Result<Vec<f64>> {
    // Return from the last wheel position with real input. The last ordinary control in
    // the fixture is immediately before the overflowing group's fallback in Tab order.
    ui.scroll(800. / 40., 0.).await?;
    anyhow::ensure!(
        scroll_offset(&read(ui).await?) == 0.,
        "Group did not return to its start"
    );
    ui.find_by_id("no-media-trigger").await?.focus().await?;
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = snapshot
        .unique_node_by_automation_id("group")
        .unwrap()
        .bounds;
    let outline_bounds = [bounds.x, bounds.y, bounds.width, bounds.height];
    let no_outline = outline_pixels(&ui.screenshot_full().await?, outline_bounds);
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        snapshot
            .unique_node_by_automation_id("group")
            .is_some_and(|node| node.focused),
        "Tab did not stop on the overflowing group"
    );
    let with_outline = outline_pixels(&ui.screenshot_full().await?, outline_bounds);
    let ring = if super::choice().1 == "dark" { 63 } else { 208 };
    for i in [1, 3, 5, 6] {
        anyhow::ensure!(
            with_outline[i]
                .iter()
                .all(|value| value.abs_diff(ring) <= 2)
                && no_outline[i] != with_outline[i],
            "Attachment group focus outline at {i}: {:?}; expected around {ring}",
            with_outline[i],
        );
    }
    for i in [0, 2, 4] {
        anyhow::ensure!(
            with_outline[i] == no_outline[i],
            "Attachment group focus leaked at {i}: {:?} vs {:?}",
            with_outline[i],
            no_outline[i],
        );
    }
    anyhow::ensure!(
        with_outline[7][0].abs_diff(no_outline[7][0]) < ring.abs_diff(no_outline[7][0]) / 3,
        "Attachment focus outline must fade on the trailing edge"
    );
    let mut offsets = Vec::new();
    for (key, expected) in [
        (NamedKey::Home, 0.),
        (NamedKey::ArrowRight, 272.),
        (NamedKey::ArrowRight, 476.),
        (NamedKey::End, 476.),
        (NamedKey::ArrowLeft, 272.),
        (NamedKey::PageUp, 272.),
        (NamedKey::ArrowLeft, 0.),
    ] {
        ui.press_key(Key::Named(key)).await?;
        let actual = scroll_offset(&read(ui).await?);
        anyhow::ensure!(
            (actual - expected).abs() < 0.07,
            "Attachment {key:?} settled to {actual}px, expected {expected}px"
        );
        offsets.push(actual);
    }
    ui.invoke_command("attachment.keyboard-add-controls")
        .await?;
    ui.wait_for_id("group-native-control-first")
        .visible()
        .await?;
    ui.find_by_id("no-media-trigger").await?.focus().await?;
    let after_outline = outline_pixels(&ui.screenshot_full().await?, outline_bounds);
    anyhow::ensure!(
        after_outline[1] == no_outline[1] && after_outline[3] == no_outline[3],
        "Moving focus away must remove the group outline"
    );
    for (id, expected) in [
        ("group-native-control-first", 0.),
        ("group-native-control-second", 476.),
    ] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        let actual = scroll_offset(&read(ui).await?);
        anyhow::ensure!(
            ui.semantics_snapshot()
                .await?
                .unique_node_by_automation_id(id)
                .is_some_and(|node| node.focused),
            "Tab did not reach {id}"
        );
        let child_pixels = outline_pixels(&ui.screenshot_full().await?, outline_bounds);
        anyhow::ensure!(
            child_pixels[1] == no_outline[1] && child_pixels[3] == no_outline[3],
            "A focused descendant must not draw the group outline"
        );
        anyhow::ensure!(
            (actual - expected).abs() < 0.07,
            "Focus on {id} settled to {actual}px, expected {expected}px"
        );
        offsets.push(actual);
    }
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let pressed = ui.press_key(Key::Named(NamedKey::Tab)).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    pressed?;
    for (key, expected) in [(NamedKey::ArrowRight, 476.), (NamedKey::ArrowLeft, 272.)] {
        ui.press_key(Key::Named(key)).await?;
        let actual = scroll_offset(&read(ui).await?);
        anyhow::ensure!(
            ui.semantics_snapshot()
                .await?
                .unique_node_by_automation_id("group-native-control-first")
                .is_some_and(|node| node.focused),
            "Directional scroll moved focus away from the button"
        );
        anyhow::ensure!(
            (actual - expected).abs() < 0.07,
            "Arrow on a focused button: {key:?} settled to {actual}px, expected {expected}px"
        );
        offsets.push(actual);
    }
    ui.find_by_id("group-native-editor").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Home)).await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    ui.type_text("X").await?;
    // The focused input keeps scheduling caret blinks. Read the committed frame directly.
    ui.render_frame().await?;
    let actual = scroll_offset(&read_current_frame(ui).await?);
    let snapshot = ui.semantics_snapshot().await?;
    let editor = snapshot
        .unique_node_by_automation_id("group-native-editor")
        .ok_or_else(|| anyhow::anyhow!("Missing focused editor"))?;
    anyhow::ensure!(
        editor.focused && editor.value == Some(AutomationValue::Text("FXilename".into())),
        "Editor did not keep its arrow input: {:?}",
        editor.value
    );
    anyhow::ensure!(
        (actual - 272.).abs() < 0.07,
        "Editing unexpectedly scrolled to {actual}px"
    );
    offsets.push(actual);
    ui.find_by_id("group-native-claimed-arrow")
        .await?
        .focus()
        .await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    let report = read(ui).await?;
    let actual = scroll_offset(&report);
    anyhow::ensure!(
        report["state"]["events"] == json!(["claimed-arrow"]),
        "The focused control lost its own arrow handler"
    );
    anyhow::ensure!(
        (actual - 272.).abs() < 0.07,
        "A claimed arrow scrolled to {actual}px"
    );
    offsets.push(actual);
    Ok(offsets)
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    ui.wait_for_id("h-default-trigger").visible().await?;
    let mut phases = Vec::new();
    let mut state_frames = serde_json::Map::new();
    for name in ["done", "idle", "uploading", "processing", "error"] {
        ui.invoke_command(format!("attachment.{name}")).await?;
        phases.push(json!({"name":name,"snapshot":read(&ui).await?}));
        if name == "done" {
            verify_ready_image_cover(&ui).await?;
        }
        if name == "idle" {
            ui.move_mouse((890., 890.)).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let frame = format!("artifacts/native-attachment-idle-{style}-{mode}.png");
            ui.screenshot_full().await?.save(&frame)?;
            let hash = format!("{:x}", Sha256::digest(std::fs::read(&frame)?));
            state_frames.insert(name.into(), json!({"frame": frame, "sha256": hash}));
        }
    }
    ui.invoke_command("attachment.done").await?;
    for id in ["h-default-action", "h-default-trigger"] {
        let s = ui.semantics_snapshot().await?;
        let b = s
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?
            .bounds;
        ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
            .await?;
    }
    ui.find_by_id("h-default-trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    phases.push(json!({"name":"activated","snapshot":read(&ui).await?}));
    ui.invoke_command("attachment.disabled").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    for id in ["h-default-action", "h-default-trigger"] {
        let snapshot = ui.semantics_snapshot().await?;
        let b = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
        ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
            .await?;
    }
    phases.push(json!({"name":"disabled","snapshot":read(&ui).await?}));
    ui.invoke_command("attachment.reset").await?;
    ui.invoke_command("attachment.resize").await?;
    phases.push(json!({"name":"resize","snapshot":read(&ui).await?}));
    ui.move_mouse((890., 890.)).await?;
    let frame = format!("artifacts/native-attachment-{style}-{mode}.png");
    ui.screenshot_full().await?.save(&frame)?;
    let wheel_offsets = verify_wheel_snap(&ui).await?;
    let keyboard_offsets = verify_viewport_keyboard(&ui).await?;
    std::fs::write(
        format!("artifacts/native-attachment-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"phases":phases,"stateFrames":state_frames,"frame":frame,"wheelOffsets":wheel_offsets,"keyboardOffsets":keyboard_offsets,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/attachment-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
