use super::{Case, scene::READING};
use gfx_ui_shadcn::gfx_ui::{
    automation::{Screenshot, UiAutomation},
    input::{Key, MouseButton, NamedKey},
    semantics::{AutomationBounds, SemanticRole},
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

async fn key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    ui.press_key(Key::Named(key)).await?;
    Ok(())
}
async fn point(ui: &UiAutomation, id: &str) -> anyhow::Result<(f32, f32)> {
    ui.find_by_id(id)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .ok_or_else(|| anyhow::anyhow!("Missing native hit geometry for {id}"))
}
async fn click(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    ui.click(point(ui, id).await?, MouseButton::Left).await?;
    Ok(())
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("trace.read").await?;
    Ok(READING
        .lock()
        .unwrap()
        .take()
        .expect("native Trace reading"))
}
async fn capture(
    ui: &UiAutomation,
    case: &Case,
    phase: &str,
    image: bool,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let mut state = read(ui).await?;
    let scene = ui.semantics_snapshot().await?;
    let focused = scene.nodes.iter().find(|node| node.focused);
    state["phase"] = json!(phase);
    state["focus"] = json!(focused.and_then(|node| node.automation_id.as_deref()));
    for id in ["trigger", "controlled-trigger"] {
        let node = scene
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?;
        let i = usize::from(id == "controlled-trigger");
        let open = state["expanded"][i].as_bool().unwrap();
        anyhow::ensure!(node.expanded == Some(open));
        anyhow::ensure!(node.controls.len() == usize::from(open));
    }
    anyhow::ensure!(
        !scene
            .nodes
            .iter()
            .any(|node| node.name.as_deref() == Some("Decorative activity icon"))
    );
    if image {
        ui.screenshot_full()
            .await?
            .save(format!("artifacts/native-trace-{}-{phase}.png", case.key()))?;
    }
    Ok(state)
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    ui.wait_for_id("controlled-detail").visible().await?;
    if case.motion() {
        return motion(&ui, &case).await;
    }
    let mut stages = Vec::new();
    macro_rules! record {
        ($phase:literal, $image:expr) => {{
            let result = capture(&ui, &case, $phase, $image).await?;
            stages.push(result);
            stages.last().unwrap()
        }};
    }
    let initial = record!("initial", true);
    anyhow::ensure!(initial["expanded"] == json!([false, true]));
    anyhow::ensure!(initial["mounted"] == json!([false, true]));
    let semantic = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        semantic.unique_node_by_automation_id("link").unwrap().role == SemanticRole::Link
    );
    anyhow::ensure!(
        semantic
            .unique_node_by_automation_id("action")
            .unwrap()
            .role
            == SemanticRole::Button
    );
    anyhow::ensure!(
        semantic
            .unique_node_by_automation_id("link")
            .unwrap()
            .url
            .as_deref()
            == Some("#details")
    );
    ui.move_mouse(point(&ui, "action").await?).await?;
    record!("hover", true);
    click(&ui, "action").await?;
    ui.move_mouse((360.0, 615.0)).await?;
    key(&ui, NamedKey::Space).await?;
    key(&ui, NamedKey::Tab).await?;
    ui.wait_for_id("link").focused(true).await?;
    key(&ui, NamedKey::Space).await?;
    key(&ui, NamedKey::Enter).await?;
    key(&ui, NamedKey::Tab).await?;
    let focus = record!("focus", true);
    anyhow::ensure!(
        focus["focus"] == "trigger"
            && focus["values"]["actions"] == 2
            && focus["values"]["links"] == 1
    );
    key(&ui, NamedKey::Enter).await?;
    ui.wait_for_id("detail").visible().await?;
    let open = record!("open", true);
    anyhow::ensure!(open["expanded"] == json!([true, true]));
    click(&ui, "controlled-trigger").await?;
    let veto = record!("veto", false);
    anyhow::ensure!(veto["expanded"][1] == true && veto["values"]["attempts"] == 1);
    ui.invoke_command("trace.allow-error").await?;
    click(&ui, "controlled-trigger").await?;
    ui.move_mouse((360.0, 615.0)).await?;
    let closed = record!("controlled-closed", true);
    anyhow::ensure!(
        closed["expanded"][1] == false
            && closed["mounted"][1] == true
            && closed["boxes"]["controlled-detail"].is_null()
    );
    ui.invoke_command("trace.reset").await?;
    click(&ui, "trigger").await?;
    ui.move_mouse((360.0, 615.0)).await?;
    let reset = record!("reset", true);
    anyhow::ensure!(
        reset["expanded"] == json!([false, true]) && reset["mounted"] == json!([false, true])
    );
    std::fs::write(
        format!("artifacts/native-trace-{}.json", case.key()),
        serde_json::to_vec(&stages)?,
    )?;
    println!("{} native Trace states for {}", stages.len(), case.key());
    Ok(())
}

fn title_pixels(frame: &Screenshot, bounds: AutomationBounds) -> Vec<u8> {
    let scale = frame.width() as f32 / 720.0;
    let y0 = (bounds.y * scale).ceil() as usize;
    let y1 = ((bounds.y + bounds.height) * scale).floor() as usize;
    let x0 = (bounds.x * scale).ceil() as usize;
    let x1 = ((bounds.x + bounds.width) * scale).floor() as usize;
    let stride = frame.width() as usize * 4;
    (y0..y1)
        .flat_map(|y| {
            frame.rgba8()[y * stride + x0 * 4..y * stride + x1 * 4]
                .iter()
                .copied()
        })
        .collect()
}

async fn motion(ui: &UiAutomation, case: &Case) -> anyhow::Result<()> {
    let title = ui
        .find_by_id("status-title")
        .await?
        .snapshot()
        .await?
        .bounds;
    ui.invoke_command("trace.quiet").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let steady = title_pixels(&ui.screenshot_full().await?, title);
    ui.invoke_command("trace.run").await?;
    anyhow::ensure!(
        !ui.semantics_snapshot().await?.idle,
        "Running title must schedule Motion frames"
    );
    let timer = Instant::now();
    let mut max_delta = 0;
    let mut sample = None;
    while timer.elapsed() < Duration::from_millis(1700) {
        let image = ui.screenshot_full().await?;
        let delta = title_pixels(&image, title)
            .iter()
            .zip(&steady)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or_default();
        if delta > max_delta {
            max_delta = delta;
            sample = Some(image);
        }
        if timer.elapsed() >= Duration::from_millis(900) && max_delta >= 28 {
            break;
        }
        ui.render_frame().await?;
    }
    anyhow::ensure!(
        max_delta >= 28,
        "Native shimmer failed to reach glyph paint: {max_delta}"
    );
    sample
        .unwrap()
        .save(format!("artifacts/native-trace-{}-shimmer.png", case.key()))?;
    ui.invoke_command("trace.quiet").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    click(ui, "trigger").await?;
    let timer = Instant::now();
    let first_height = loop {
        let reading = read(ui).await?;
        if let Some(height) = reading["boxes"]["content"]["height"]
            .as_f64()
            .filter(|h| *h >= 1.0)
        {
            break height;
        }
        anyhow::ensure!(
            timer.elapsed() < Duration::from_secs(3),
            "Trace panel did not begin opening"
        );
        ui.render_frame().await?;
    };
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let expanded = read(ui).await?;
    let full_height = expanded["boxes"]["content"]["height"].as_f64().unwrap();
    anyhow::ensure!(
        first_height < full_height,
        "Open was not presented through an intermediate height"
    );
    click(ui, "trigger").await?;
    let exit = read(ui).await?;
    anyhow::ensure!(exit["expanded"][0] == false && exit["mounted"][0] == true);
    click(ui, "trigger").await?;
    let reversal = read(ui).await?;
    anyhow::ensure!(reversal["expanded"][0] == true && reversal["mounted"][0] == true);
    anyhow::ensure!(exit["body_ids"][0].is_string());
    anyhow::ensure!(
        exit["body_ids"][0] == expanded["body_ids"][0]
            && exit["body_ids"][0] == reversal["body_ids"][0]
    );
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    anyhow::ensure!(read(ui).await?["boxes"]["content"]["height"] == full_height);
    click(ui, "trigger").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    anyhow::ensure!(read(ui).await?["mounted"][0] == false);
    ui.invoke_command("trace.run").await?;
    ui.invoke_command("trace.hide").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.invoke_command("trace.show").await?;
    ui.wait_for_id("status-title").visible().await?;
    anyhow::ensure!(
        !ui.semantics_snapshot().await?.idle,
        "Shown running title must resume its decorative cycle"
    );
    ui.invoke_command("trace.reduce").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let reduced = title_pixels(&ui.screenshot_full().await?, title);
    anyhow::ensure!(
        reduced == steady,
        "Reduced Motion should restore solid glyph paint"
    );
    std::fs::write(
        format!("artifacts/native-trace-{}.json", case.key()),
        serde_json::to_vec(&json!({
            "shimmer_max_channel_change": max_delta, "opening_height": first_height,
            "full_height": full_height, "exit_retained": exit["mounted"][0], "reversed_open": reversal["expanded"][0],
            "reduced_motion_restores_solid": reduced == steady, "hidden_shimmer_reaches_idle": true, "reversal_retains_identity": true,
        }))?,
    )?;
    println!(
        "Native Trace Motion {} verified through shimmer, opening, reversal and removal",
        case.key()
    );
    Ok(())
}
