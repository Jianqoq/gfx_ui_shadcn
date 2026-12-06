use super::{Case, scene::READING};
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{automation::UiAutomation, input::MouseButton},
    resizable::ResizableOrientation,
};
use serde_json::{Value, json};
use std::time::Duration;

async fn track(ui: &UiAutomation, edges: bool) -> anyhow::Result<(f32, f32)> {
    let id = if edges { "primary" } else { "first" };
    let bounds = ui.find_by_id(id).await?.snapshot().await?.bounds;
    if edges {
        Ok((bounds.x + bounds.width, bounds.y + 46.))
    } else {
        bounds
            .center()
            .ok_or_else(|| anyhow::anyhow!("missing splitter"))
    }
}

async fn record(ui: &UiAutomation, phases: &mut Vec<Value>, phase: &str) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("resizable.read").await?;
    let reading = READING
        .lock()
        .unwrap()
        .take()
        .expect("native cursor reading");
    let cursor = match reading["cursor"].as_str() {
        Some("Default") => "auto",
        Some("EwResize") => "ew-resize",
        Some("NsResize") => "ns-resize",
        Some("EResize") => "e-resize",
        Some("WResize") => "w-resize",
        Some("NResize") => "n-resize",
        Some("SResize") => "s-resize",
        icon => anyhow::bail!("unexpected cursor at {phase}: {icon:?}"),
    };
    phases.push(json!({"phase": phase, "cursor": cursor, "layout": reading["layout"]}));
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let vertical = case.orientation == ResizableOrientation::Vertical;
    let high = if vertical { 328. } else { 608. };
    let direction = if case.direction == Direction::Rtl {
        "rtl"
    } else {
        "ltr"
    };
    ui.wait_for_id("primary").visible().await?;
    let grip = track(&ui, case.edges).await?;
    let axis = if vertical { grip.1 } else { grip.0 };
    let position = |location, cross| {
        if vertical {
            (grip.0 + cross, location)
        } else {
            (location, grip.1 + cross)
        }
    };
    let mut phases = Vec::new();

    ui.move_mouse(grip).await?;
    record(&ui, &mut phases, "hover").await?;
    ui.mouse_down(MouseButton::Left).await?;
    for (phase, location, cross) in [
        ("reached-high", high, 0.),
        ("blocked-high", high + 8., 0.),
        ("perpendicular", high + 8., 12.),
        ("reversed", axis + 10., 0.),
        ("reached-low", 20., 0.),
        ("blocked-low", 12., 0.),
    ] {
        ui.move_mouse(position(location, cross)).await?;
        record(&ui, &mut phases, phase).await?;
    }
    ui.mouse_up(MouseButton::Left).await?;
    record(&ui, &mut phases, "released").await?;
    let (x, y) = track(&ui, case.edges).await?;
    ui.move_mouse((x, y)).await?;
    record(&ui, &mut phases, "hover-again").await?;
    ui.invoke_command("resizable.disable").await?;
    ui.move_mouse((x + 2., y + 2.)).await?;
    record(&ui, &mut phases, "disabled").await?;

    let report = json!({"style": case.style, "mode": case.mode, "orientation": case.axis(),
        "direction": direction, "edges": case.edges, "phases": phases});
    std::fs::write(
        format!("artifacts/native-resizable-cursor-{}.json", case.key()),
        serde_json::to_vec_pretty(&report)?,
    )?;
    let browser: Value =
        serde_json::from_slice(&std::fs::read("artifacts/browser-resizable-cursor.json")?)?;
    let corresponding = browser["scenes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|scene| {
            ["style", "mode", "orientation", "direction", "edges"]
                .iter()
                .all(|&key| scene[key] == report[key])
        })
        .ok_or_else(|| anyhow::anyhow!("missing browser scene for {}", case.key()))?;
    let phases = report["phases"].as_array().unwrap();
    let expected = corresponding["phases"].as_array().unwrap();
    anyhow::ensure!(phases.len() == expected.len());
    for (native, browser) in phases.iter().zip(expected) {
        anyhow::ensure!(
            native["phase"] == browser["phase"] && native["cursor"] == browser["cursor"],
            "{}: native cursor {} vs browser {}",
            native["phase"],
            native["cursor"],
            browser["cursor"]
        );
    }
    Ok(())
}
