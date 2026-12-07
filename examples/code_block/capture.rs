use super::{
    Case,
    scene::{PLAIN, READING},
};
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationSelector, UiAutomation},
    clipboard,
    input::{Key, MouseButton, NamedKey},
    semantics::SemanticRole,
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

async fn key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    ui.press_key(Key::Named(key)).await?;
    Ok(())
}
async fn click(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    let point = ui
        .find_by_id(id)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .unwrap();
    ui.mouse_down_at(point, MouseButton::Left).await?;
    ui.mouse_up_at(point, MouseButton::Left).await?;
    Ok(())
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
    screenshot: bool,
) -> anyhow::Result<()> {
    // The owner's pending expiry is counted as work. Capture the acknowledged
    // frame while the copied state is still live.
    if phase != "copied" {
        ui.wait_until_idle(Duration::from_secs(5)).await?;
    }
    ui.invoke_command("code.read").await?;
    let mut state = READING
        .lock()
        .unwrap()
        .take()
        .expect("native Code Block reading");
    let snapshot = ui.semantics_snapshot().await?;
    let copy_announcement = if let Some(button) = snapshot.unique_node_by_automation_id("code-copy")
    {
        let mut peers = snapshot
            .nodes
            .iter()
            .filter(|node| node.role == SemanticRole::Status && node.parent == button.parent);
        let status = peers
            .next()
            .ok_or_else(|| anyhow::anyhow!("Copy live region is missing"))?;
        anyhow::ensure!(
            peers.next().is_none() && status.visible && !status.focusable && !status.clickable,
            "Copy live region must be a visible semantic peer without input actions"
        );
        Some(status.name.as_deref().unwrap_or_default())
    } else {
        None
    };
    let mut focus = None;
    let mut name = None;
    let mut nodes = serde_json::Map::new();
    for (native, slot) in [
        ("code-block", "block"),
        ("code-content", "content"),
        ("code-viewport", "viewport"),
        ("code-header", "header"),
        ("code-title", "title"),
        ("code-actions", "actions"),
        ("code-copy", "copy-button"),
        ("code-footer", "footer"),
        ("code-source", "source"),
        ("code-body", "body"),
        ("code-wrap", "wrap"),
    ] {
        if let Some(node) = snapshot.unique_node_by_automation_id(native) {
            let b = node.bounds;
            nodes.insert(
                slot.into(),
                json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height}),
            );
            if node.focused {
                focus = Some(match slot {
                    "copy-button" => "copy",
                    "viewport" => "content",
                    _ => slot,
                });
            }
            if slot == "copy-button" {
                name = node.name.clone();
            }
        }
    }
    state["nodes"] = Value::Object(nodes);
    state["focus"] = json!(focus);
    state["copy"] = json!(name);
    state["copyAnnouncement"] = json!(copy_announcement);
    phases.push(json!({"phase":phase, "state":state}));
    if screenshot {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-code-block-{}-{phase}.png",
            case.key()
        ))?;
    }
    Ok(())
}

struct ClipboardRestore(String);
impl Drop for ClipboardRestore {
    fn drop(&mut self) {
        let _ = clipboard::set_text(self.0.as_str());
    }
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    if case.rail_capture() {
        return super::rail_capture::run(&ui, &case).await;
    }
    if std::env::var_os("SHADCN_TEST_CODE_DRAG").is_some() {
        return capture_selection_drag(&ui, &case).await;
    }
    let mut phases = Vec::new();
    macro_rules! record {
        ($phase:literal, $image:expr) => {
            record(&ui, &mut phases, &case, $phase, $image).await?
        };
    }
    ui.wait_for_id("code-content").visible().await?;
    record!("initial", true);
    match case.kind.as_str() {
        "plain" => {
            key(&ui, NamedKey::Tab).await?;
            ui.wait_for_id("code-copy").focused(true).await?;
            key(&ui, NamedKey::Tab).await?;
            ui.wait_for_id("code-viewport").focused(true).await?;
            record!("focus", true);
            key(&ui, NamedKey::ArrowRight).await?;
            ui.invoke_command("code.read").await?;
            anyhow::ensure!(
                READING.lock().unwrap().as_ref().unwrap()["scroll"][0]
                    .as_f64()
                    .unwrap()
                    > 0.,
                "Code Block did not scroll on ArrowRight"
            );
            ui.invoke_command("code.end-x").await?;
            record!("end-x", true);
            if case.style == "nova"
                && case.mode == "light"
                && std::env::var_os("SHADCN_TEST_CLIPBOARD").is_some()
            {
                let _restore = ClipboardRestore(clipboard::get_text()?);
                click(&ui, "code-copy").await?;
                ui.wait_for(AutomationSelector::by_id("code-copy").named("Copied"))
                    .visible()
                    .await?;
                anyhow::ensure!(
                    clipboard::get_text()?.replace("\r\n", "\n") == PLAIN,
                    "Wrong native clipboard text"
                );
                record!("copied", true);
                ui.wait_for_name("Copy").visible().await?;
                record!("expired", false);
            }
        }
        "sectioned" => {
            ui.invoke_command("code.select").await?;
            record!("selected", false);
        }
        "diff" => {
            click(&ui, "code-wrap").await?;
            record!("wrapped", true);
        }
        "vertical" => {
            key(&ui, NamedKey::Tab).await?;
            key(&ui, NamedKey::End).await?;
            record!("end-y", true);
            key(&ui, NamedKey::Home).await?;
            record!("home", false);
        }
        "rtl" | "empty" => {}
        _ => anyhow::bail!("Unknown Code Block case {}", case.kind),
    }
    std::fs::write(
        format!("artifacts/native-code-block-{}.json", case.key()),
        serde_json::to_vec(&phases)?,
    )?;
    println!(
        "{} native Code Block states for {}",
        phases.len(),
        case.key()
    );
    Ok(())
}

async fn capture_selection_drag(ui: &UiAutomation, case: &Case) -> anyhow::Result<()> {
    use gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep;

    async fn read(ui: &UiAutomation, axis: usize) -> anyhow::Result<Value> {
        ui.invoke_command("code.read").await?;
        let state = READING.lock().unwrap().take().unwrap();
        Ok(json!({
            "offset": state["scroll"][axis],
            "maximum": state["maximum"][axis],
            "selected": state["selected"],
        }))
    }
    async fn wait_for_edge(
        ui: &UiAutomation,
        axis: usize,
        reached: impl Fn(f64, f64) -> bool,
    ) -> anyhow::Result<Value> {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let state = read(ui, axis).await?;
            let offset = state["offset"].as_f64().unwrap();
            let maximum = state["maximum"].as_f64().unwrap();
            if reached(offset, maximum) {
                return Ok(state);
            }
            anyhow::ensure!(
                Instant::now() < deadline,
                "Stationary selection did not scroll: {state}"
            );
            sleep(Duration::from_millis(12)).await;
        }
    }

    let vertical = case.kind == "vertical";
    anyhow::ensure!(vertical || case.kind == "plain");
    let axis = usize::from(vertical);
    ui.wait_for_id("code-viewport").visible().await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let viewport = ui
        .find_by_id("code-viewport")
        .await?
        .snapshot()
        .await?
        .bounds;
    let extent = if vertical {
        viewport.height
    } else {
        viewport.width
    };
    let point = |distance| {
        if vertical {
            (viewport.x + 29.0, viewport.y + distance)
        } else {
            (viewport.x + distance, viewport.y + 22.0)
        }
    };
    let mut phases = Vec::new();
    let mut record = |phase, state| phases.push(json!({"phase": phase, "state": state}));
    let start = if vertical { 22.0 } else { 29.0 };
    let center = extent / 2.0;
    ui.mouse_down_at(point(start), MouseButton::Left).await?;
    let drag = async {
        for step in 1..=3 {
            ui.move_mouse(point(start + (center - start) * step as f32 / 3.0))
                .await?;
        }
        let middle = read(ui, axis).await?;
        anyhow::ensure!(
            middle["offset"].as_f64() == Some(0.0) && middle["selected"] != "",
            "Center drag did not select without scrolling: {middle}"
        );
        record("center", middle);
        ui.move_mouse(point(extent - 8.0)).await?;
        record(
            "near-edge",
            wait_for_edge(ui, axis, |offset, _| offset > 0.0).await?,
        );
        ui.move_mouse(point(center)).await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        let returned = read(ui, axis).await?;
        record("reentered", returned.clone());
        sleep(Duration::from_millis(120)).await;
        let settled = read(ui, axis).await?;
        anyhow::ensure!(
            settled == returned,
            "Dragging back inside changed the settled drag state: {returned} -> {settled}"
        );
        record("reentered-held", settled);
        ui.move_mouse(point(extent - 1.0)).await?;
        wait_for_edge(ui, axis, |offset, maximum| {
            maximum > 0.0 && offset == maximum
        })
        .await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        let end = read(ui, axis).await?;
        let suffix = if vertical {
            "event 13  complete"
        } else {
            "--nocapture"
        };
        anyhow::ensure!(
            end["selected"].as_str().unwrap().contains(suffix),
            "Selection did not extend to {suffix}: {end}"
        );
        record("edge-held", end);
        ui.move_mouse(point(19.0)).await?;
        record(
            "reverse",
            wait_for_edge(ui, axis, |offset, maximum| offset > 0.0 && offset < maximum).await?,
        );
        Ok::<_, anyhow::Error>(())
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    drag?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let released = read(ui, axis).await?;
    record("released", released.clone());
    sleep(Duration::from_millis(120)).await;
    let held = read(ui, axis).await?;
    anyhow::ensure!(
        released == held,
        "Releasing the pointer did not settle the current selection"
    );
    record("released-held", held);
    std::fs::write(
        format!("artifacts/native-code-block-drag-{}.json", case.key()),
        serde_json::to_vec(&phases)?,
    )?;
    println!("{} selection drag states for {}", phases.len(), case.key());
    Ok(())
}
