use super::Case;
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::{AutomationBounds, SemanticRole},
};
use serde_json::{Value, json};
use std::{sync::Mutex, time::Duration};

static READING: Mutex<Option<Value>> = Mutex::new(None);

pub fn report(open: bool, open_mobile: bool, mobile: bool, actions: u32) {
    *READING.lock().unwrap() = Some(json!({
        "open": open, "openMobile": open_mobile, "isMobile": mobile, "actions": actions
    }));
}

async fn bounds(ui: &UiAutomation, id: &str) -> anyhow::Result<AutomationBounds> {
    Ok(ui.find_by_id(id).await?.snapshot().await?.bounds)
}

async fn click(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    let target = bounds(ui, id)
        .await?
        .center()
        .ok_or_else(|| anyhow::anyhow!("Missing Sidebar box {id}"))?;
    Ok(ui.click(target, MouseButton::Left).await?)
}

async fn shortcut(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    ui.press_key(Key::Character("b".into())).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}

async fn record(ui: &UiAutomation, case: &Case, phase: &str, image: bool) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.invoke_command("sidebar.read").await?;
    let values = READING
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| anyhow::anyhow!("Missing Sidebar state"))?;
    let snapshot = ui.semantics_snapshot().await?;
    let mut boxes = serde_json::Map::new();
    for node in &snapshot.nodes {
        if let Some(id) = &node.automation_id {
            let b = node.bounds;
            boxes.insert(
                id.clone(),
                json!({"x": b.x, "y": b.y, "width": b.width, "height": b.height}),
            );
        }
    }
    let focus = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.clone());
    let popup = snapshot
        .nodes
        .iter()
        .find(|n| n.role == SemanticRole::Dialog && n.name.as_deref() == Some("Sidebar"));
    if let Some(popup) = popup {
        let b = popup.bounds;
        boxes.insert(
            "mobile".into(),
            json!({"x": b.x, "y": b.y, "width": b.width, "height": b.height}),
        );
        anyhow::ensure!(
            popup.modal && popup.labelled_by.len() == 1 && popup.described_by.len() == 1,
            "Mobile Sheet accessibility: {popup:?}"
        );
    }
    let frame = if image {
        let path = format!("artifacts/native-sidebar-{}-{phase}.png", case.key());
        ui.screenshot_full().await?.save(&path)?;
        Some(path)
    } else {
        None
    };
    Ok(json!({"phase":phase, "values":values, "boxes":boxes, "focus":focus, "frame":frame}))
}

fn metric(record: &Value, id: &str, coordinate: &str) -> f64 {
    record["boxes"][id][coordinate].as_f64().unwrap_or(f64::NAN)
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    ui.wait_for_id("overview").visible().await?;
    let mut states = Vec::new();
    macro_rules! save {
        ($phase:literal, $image:expr) => {{
            states.push(record(&ui, &case, $phase, $image).await?);
            states.last().unwrap()
        }};
    }
    let expanded = save!("expanded", true);
    let expected = if case.scene == "inline" { 220.0 } else { 256.0 };
    if case.right() {
        anyhow::ensure!(
            metric(expanded, "main", "width") == 960.0 - expected,
            "Right gap {expanded}"
        );
    } else {
        anyhow::ensure!(
            metric(expanded, "main", "x") == expected,
            "Left gap {expanded}"
        );
    }
    anyhow::ensure!(
        metric(expanded, "overview", "height") == 32.0
            && metric(expanded, "projects", "height") == 28.0
            && metric(expanded, "settings", "height") == 48.0,
        "Menu sizes {expanded}"
    );
    let footer_y = if matches!(case.scene.as_str(), "floating" | "inset") {
        492.0
    } else {
        500.0
    };
    anyhow::ensure!(
        metric(expanded, "footer", "y") == footer_y && metric(expanded, "footer", "height") == 40.0,
        "Footer must keep its full size: {expanded}"
    );
    let overview = bounds(&ui, "overview").await?;
    ui.move_mouse(overview.center().unwrap()).await?;
    save!("hover-action", true);
    click(&ui, "actions").await?;
    anyhow::ensure!(save!("activated-action", false)["values"]["actions"] == 1);
    ui.move_mouse((overview.x + 24.0, overview.y + 86.0))
        .await?;
    ui.scroll(0.0, -4.0).await?;
    let scrolled = save!("scrolled", true);
    anyhow::ensure!(
        metric(scrolled, "group-label", "y") < f64::from(overview.y) - 32.0,
        "Scroll viewport did not move: {scrolled}"
    );
    ui.scroll(0.0, 20.0).await?;
    click(&ui, "toggle").await?;
    let collapsed = save!("collapsed", true);
    anyhow::ensure!(collapsed["values"]["open"] == false);
    if case.scene == "inline" {
        anyhow::ensure!(
            metric(collapsed, "main", "x") == 220.0 && !collapsed["boxes"]["recent"].is_null()
        );
    } else if case.right() {
        anyhow::ensure!(
            metric(collapsed, "main", "width") == 960.0
                && metric(collapsed, "overview", "x") > 960.0,
            "Offcanvas geometry {collapsed}"
        );
        ui.click((957.0, 500.0), MouseButton::Left).await?;
        anyhow::ensure!(save!("rail-open", false)["values"]["open"] == true);
        shortcut(&ui).await?;
        anyhow::ensure!(save!("rail-closed", false)["values"]["open"] == false);
    } else {
        anyhow::ensure!(
            metric(collapsed, "overview", "width") == 32.0
                && collapsed["boxes"]["actions"].is_null()
                && collapsed["boxes"]["recent"].is_null(),
            "Icon geometry {collapsed}"
        );
        ui.move_mouse(bounds(&ui, "overview").await?.center().unwrap())
            .await?;
        ui.wait_for_name("Open overview").visible().await?;
        save!("tooltip", true);
    }
    ui.move_mouse((468.0, 400.0)).await?;
    ui.resize_logical(620, 540).await?;
    let narrow = save!("narrow", false);
    anyhow::ensure!(
        narrow["values"]["isMobile"] == true && narrow["values"]["openMobile"] == false,
        "Narrow state {narrow}"
    );
    if case.scene == "inline" {
        anyhow::ensure!(
            !narrow["boxes"]["overview"].is_null() && narrow["boxes"]["mobile"].is_null()
        );
    } else {
        anyhow::ensure!(
            narrow["boxes"]["overview"].is_null() && narrow["boxes"]["mobile"].is_null(),
            "Closed mobile Sheet {narrow}"
        );
        click(&ui, "toggle").await?;
        ui.wait_for_role(SemanticRole::Dialog).visible().await?;
        let mobile = save!("mobile", true);
        anyhow::ensure!(
            metric(mobile, "mobile", "width") == 465.0
                && mobile["values"]["openMobile"] == true
                && !mobile["boxes"]["recent"].is_null(),
            "Mobile Sheet geometry {mobile}"
        );
        ui.resize_logical(680, 540).await?;
        let capped = save!("mobile-capped", false);
        anyhow::ensure!(
            metric(capped, "mobile", "width") == 384.0 && capped["values"]["openMobile"] == true,
            "Sheet capped width {capped}"
        );
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        let closed = save!("mobile-closed", false);
        anyhow::ensure!(
            closed["boxes"]["mobile"].is_null()
                && closed["values"]["openMobile"] == false
                && closed["focus"] == "toggle",
            "Mobile Sheet failed to close and return focus {closed}"
        );
        shortcut(&ui).await?;
        anyhow::ensure!(save!("mobile-shortcut", false)["values"]["openMobile"] == true);
        ui.resize_logical(960, 540).await?;
        let wide = save!("wide-again", false);
        anyhow::ensure!(
            wide["values"]["open"] == false
                && wide["values"]["openMobile"] == true
                && wide["boxes"]["mobile"].is_null(),
            "Independent branch state {wide}"
        );
        ui.resize_logical(620, 540).await?;
        let retained = save!("mobile-restored", false);
        anyhow::ensure!(
            !retained["boxes"]["mobile"].is_null() && retained["values"]["openMobile"] == true
        );
    }
    let report = json!({"key":case.key(), "states":states});
    std::fs::write(
        format!("artifacts/native-sidebar-{}.json", case.key()),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!(
        "Sidebar {}: {} validated native states",
        case.key(),
        states.len()
    );
    Ok(())
}
