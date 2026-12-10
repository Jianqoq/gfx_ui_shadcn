use super::{Case, scene::READING};
use gfx_ui_shadcn::{
    drawer::DrawerDirection,
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, MouseButton, NamedKey},
        semantics::{AutomationBounds, SemanticRole},
    },
};
use serde_json::{Value, json};
use std::time::Duration;

pub(super) async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("drawer.read").await?;
    READING
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| anyhow::anyhow!("Missing native Drawer reading"))
}
pub(super) async fn key(ui: &UiAutomation, name: NamedKey) -> anyhow::Result<()> {
    Ok(ui.press_key(Key::Named(name)).await?)
}
pub(super) async fn click(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    let target = ui.find_by_id(id).await?.snapshot().await?;
    let point = target
        .bounds
        .center()
        .ok_or_else(|| anyhow::anyhow!("No native hit geometry for {id}"))?;
    Ok(ui.click(point, MouseButton::Left).await?)
}

async fn bounds(ui: &UiAutomation, id: &str) -> anyhow::Result<AutomationBounds> {
    Ok(ui.find_by_id(id).await?.snapshot().await?.bounds)
}

fn dimension(data: &Value, id: &str, field: &str) -> f32 {
    data["boxes"][id][field].as_f64().unwrap_or(f64::NAN) as f32
}

async fn drag(ui: &UiAutomation, case: &Case, amount: f32) -> anyhow::Result<()> {
    let sample = read(ui).await?;
    let popup = bounds(ui, "popup").await?;
    let from = (
        popup.x - dimension(&sample, "popup", "x")
            + dimension(&sample, "swipe-handle", "x")
            + dimension(&sample, "swipe-handle", "width") / 2.0,
        popup.y - dimension(&sample, "popup", "y")
            + dimension(&sample, "swipe-handle", "y")
            + dimension(&sample, "swipe-handle", "height") / 2.0,
    );
    anyhow::ensure!(
        from.0.is_finite() && from.1.is_finite(),
        "Missing handle in {sample}"
    );
    let delta = match case.direction() {
        DrawerDirection::Up => (0.0, -amount),
        DrawerDirection::Left => (-amount, 0.0),
        DrawerDirection::Right => (amount, 0.0),
        DrawerDirection::Down => (0.0, amount),
    };
    ui.mouse_down_at(from, MouseButton::Left).await?;
    for step in 1..=12 {
        let p = step as f32 / 12.0;
        ui.move_mouse((from.0 + delta.0 * p, from.1 + delta.1 * p))
            .await?;
    }
    let moved = bounds(ui, "popup").await?;
    let (initial, current) = if delta.0 != 0.0 {
        (popup.x, moved.x)
    } else {
        (popup.y, moved.y)
    };
    let expected = if delta.0 != 0.0 { delta.0 } else { delta.1 };
    anyhow::ensure!(
        (current - initial - expected).abs() < 0.6,
        "Drawer pointer did not move the rendered popup by {expected}px ({initial} -> {current})"
    );
    std::thread::sleep(Duration::from_millis(140));
    ui.mouse_up(MouseButton::Left).await?;
    Ok(())
}

async fn capture(
    ui: &UiAutomation,
    case: &Case,
    phase: &str,
    image: bool,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let mut state = read(ui).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let focused = snapshot.nodes.iter().find(|node| node.focused);
    state["phase"] = json!(phase);
    let mut painted = serde_json::Map::new();
    for node in &snapshot.nodes {
        if let Some(id) = &node.automation_id {
            let b = node.bounds;
            painted.insert(
                id.clone(),
                json!({"x": b.x, "y": b.y, "width": b.width, "height": b.height}),
            );
        }
    }
    state["painted"] = json!(painted);
    state["focus"] = json!(focused.and_then(|node| node.automation_id.as_deref()));
    if let Some(popup) = snapshot.unique_node_by_automation_id("popup") {
        anyhow::ensure!(popup.role == SemanticRole::Dialog);
        let title = snapshot.unique_node_by_automation_id("title");
        let description = snapshot.unique_node_by_automation_id("description");
        state["label"] = json!(title.is_some_and(|title| popup.labelled_by == [title.id]));
        state["description"] = json!(description.is_some_and(|d| popup.described_by == [d.id]));
        state["modal"] = json!(popup.modal);
    }
    if image {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-drawer-{}-{phase}.png",
            case.key()
        ))?;
    }
    Ok(state)
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    if super::stack_motion::enabled(&case) {
        return super::stack_motion::capture(ui, &case).await;
    }
    if case.scene == "initial-open" {
        ui.wait_for_id("popup").visible().await?;
        let open = capture(&ui, &case, "initial-open", false).await?;
        anyhow::ensure!(
            open["focus"] == "popup" && open["status"] == "Open" && open["label"] == true,
            "initially open Drawer {open}"
        );
        click(&ui, "close").await?;
        let closed = capture(&ui, &case, "close", false).await?;
        anyhow::ensure!(
            closed["boxes"]["popup"].is_null() && last_reason(&closed) == Some("close-press"),
            "initially open Drawer closed {closed}"
        );
        println!("Native Drawer mounted open and handled close before any trigger action");
        return Ok(());
    }
    ui.wait_for_id("trigger").visible().await?;
    let mut states = Vec::new();
    macro_rules! save {
        ($phase:literal, $frame:expr) => {{
            states.push(capture(&ui, &case, $phase, $frame).await?);
            states.last().unwrap().clone()
        }};
    }
    let initial = save!("initial", false);
    anyhow::ensure!(
        initial["expanded"] == false && initial["boxes"]["popup"].is_null(),
        "initial {initial}"
    );
    click(&ui, "trigger").await?;
    ui.wait_for_id("popup").visible().await?;
    let open = save!("open", true);
    anyhow::ensure!(
        open["expanded"] == true
            && open["focus"] == "popup"
            && open["label"] == true
            && open["description"] == true,
        "initial focus or accessible relations {open}"
    );
    let overlay = !matches!(case.scene.as_str(), "right" | "trap");
    anyhow::ensure!(
        open["boxes"]["overlay"].is_object() == overlay,
        "overlay policy {open}"
    );
    key(&ui, NamedKey::Tab).await?;
    let tab = save!("tab", false);
    let expected_tab = if case.scene == "nested" {
        "nested-trigger"
    } else {
        "close"
    };
    anyhow::ensure!(
        tab["focus"] == expected_tab,
        "expected {expected_tab} {tab}"
    );
    if case.scene == "snap" {
        drag(&ui, &case, -175.0).await?;
        let snapped = save!("snap", true);
        let snap = snapped["values"]["snap"].as_f64().unwrap_or(f64::NAN);
        anyhow::ensure!(
            (snap - 0.56).abs() < 0.00001
                && snapped["painted"]["popup"]["y"].as_f64()
                    < open["painted"]["popup"]["y"].as_f64(),
            "snap {snapped}"
        );
    } else if case.scene == "nested" {
        click(&ui, "nested-trigger").await?;
        let nested = save!("nested", true);
        anyhow::ensure!(
            nested["focus"] == "nested-popup" && nested["boxes"]["nested-popup"].is_object(),
            "nested {nested}"
        );
        key(&ui, NamedKey::Escape).await?;
        let returned = save!("nested-return", false);
        anyhow::ensure!(
            returned["boxes"]["nested-popup"].is_null() && returned["focus"] == "nested-trigger",
            "nested focus restoration {returned}"
        );
    } else if case.scene != "trap" {
        drag(&ui, &case, 16.0).await?;
        let rebound = save!("rebound", false);
        anyhow::ensure!(
            rebound["expanded"] == true && rebound["boxes"]["popup"] == open["boxes"]["popup"],
            "rebound {rebound}"
        );
        if case.scene == "down" {
            ui.invoke_command("drawer.toggle-veto").await?;
            drag(&ui, &case, 140.0).await?;
            let veto = save!("veto", false);
            anyhow::ensure!(
                veto["expanded"] == true && last_reason(&veto) == Some("swipe"),
                "veto {veto}"
            );
            ui.invoke_command("drawer.toggle-veto").await?;
        }
        drag(
            &ui,
            &case,
            match case.scene.as_str() {
                "left" => 260.0,
                "right" => 225.0,
                _ => 140.0,
            },
        )
        .await?;
        let swiped = save!("swiped", false);
        anyhow::ensure!(
            swiped["expanded"] == false
                && swiped["boxes"]["popup"].is_null()
                && last_reason(&swiped) == Some("swipe"),
            "swipe close {swiped}"
        );
        click(&ui, "trigger").await?;
        ui.wait_for_id("popup").visible().await?;
    }
    key(&ui, NamedKey::Escape).await?;
    let escaped = save!("escape", false);
    anyhow::ensure!(
        escaped["boxes"]["popup"].is_null()
            && escaped["focus"] == "trigger"
            && last_reason(&escaped) == Some("escape-key"),
        "Escape focus restoration {escaped}"
    );
    click(&ui, "trigger").await?;
    ui.wait_for_id("popup").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    if case.scene == "snap" {
        drag(&ui, &case, -350.0).await?;
    }
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    click(&ui, "close").await?;
    let closed = save!("close", false);
    anyhow::ensure!(
        closed["boxes"]["popup"].is_null() && last_reason(&closed) == Some("close-press"),
        "close part {closed}"
    );
    if matches!(case.scene.as_str(), "down" | "right") {
        click(&ui, "trigger").await?;
        ui.wait_for_id("popup").visible().await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let center = |origin, extent| {
            dimension(&initial, "outside", origin) + dimension(&initial, "outside", extent) / 2.0
        };
        ui.click(
            (center("x", "width"), center("y", "height")),
            MouseButton::Left,
        )
        .await?;
        let dismissed = save!("outside", false);
        let reason = if case.scene == "right" {
            "focus-out"
        } else {
            "outside-press"
        };
        anyhow::ensure!(
            dismissed["boxes"]["popup"].is_null() && last_reason(&dismissed) == Some(reason),
            "outside dismiss {dismissed}"
        );
        anyhow::ensure!(
            dismissed["values"]["actions"] == u32::from(case.scene == "right"),
            "outside activation {dismissed}"
        );
    }
    std::fs::write(
        format!("artifacts/native-drawer-{}.json", case.key()),
        serde_json::to_vec_pretty(&states)?,
    )?;
    println!("{} native Drawer states for {}", states.len(), case.key());
    Ok(())
}
fn last_reason(value: &Value) -> Option<&str> {
    value["values"]["reasons"].as_array()?.last()?.as_str()
}
