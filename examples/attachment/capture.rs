use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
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

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    ui.wait_for_id("h-default-trigger").visible().await?;
    let mut phases = Vec::new();
    let mut state_frames = serde_json::Map::new();
    for name in ["done", "idle", "uploading", "processing", "error"] {
        ui.invoke_command(format!("attachment.{name}")).await?;
        phases.push(json!({"name":name,"snapshot":read(&ui).await?}));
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
    std::fs::write(
        format!("artifacts/native-attachment-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"phases":phases,"stateFrames":state_frames,"frame":frame,"wheelOffsets":wheel_offsets,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/attachment-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
