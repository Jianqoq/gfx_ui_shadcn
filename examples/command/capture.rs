use super::{Case, scene::READING};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use std::time::Duration;

async fn key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    Ok(ui.press_key(Key::Named(key)).await?)
}
async fn chord(ui: &UiAutomation, modifiers: ModifiersState, key: Key) -> anyhow::Result<()> {
    ui.set_modifiers(modifiers).await?;
    ui.press_key(key).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}
async fn point(ui: &UiAutomation, id: &str) -> anyhow::Result<(f32, f32)> {
    ui.find_by_id(id)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .ok_or_else(|| anyhow::anyhow!("Missing bounds for {id}"))
}
async fn fill(ui: &UiAutomation, value: &str) -> anyhow::Result<()> {
    ui.find_by_id("input").await?.focus().await?;
    chord(ui, ModifiersState::CONTROL, Key::Character("a".into())).await?;
    if value.is_empty() {
        key(ui, NamedKey::Backspace).await?;
    } else {
        ui.type_text(value).await?;
    }
    Ok(())
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
    screenshot: bool,
) -> anyhow::Result<()> {
    // The real text caret keeps repainting while focused. Await the finite popup motion
    // separately and sample the committed native frame instead of waiting for caret idle.
    if phase == "initial" {
        ui.wait_until_idle(Duration::from_secs(5)).await?;
    }
    if phase == "open" || phase == "closed" {
        gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep(Duration::from_millis(140)).await;
    }
    ui.semantics_snapshot().await?;
    ui.invoke_command("command.read").await?;
    let reading = READING
        .lock()
        .unwrap()
        .take()
        .expect("native command reading");
    let snapshot = ui.semantics_snapshot().await?;
    let input = snapshot.nodes_by_automation_id("input").next();
    let dialog = snapshot
        .nodes
        .iter()
        .find(|n| n.role == SemanticRole::Dialog);
    let focus = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.as_deref());
    let name = |id| snapshot.node(id).and_then(|n| n.name.as_deref());
    let active = input
        .and_then(|n| n.active_descendant)
        .and_then(|id| snapshot.node(id))
        .and_then(|n| n.automation_id.as_deref());
    let mut options: Vec<_> = snapshot
        .nodes
        .iter()
        .filter(|n| n.role == SemanticRole::ListBoxOption)
        .collect();
    options.sort_by(|a, b| a.bounds.y.total_cmp(&b.bounds.y));
    let selected = options
        .iter()
        .find(|n| n.selected == Some(true))
        .and_then(|n| n.automation_id.as_deref());
    let visible: Vec<_> = options
        .iter()
        .filter_map(|n| n.automation_id.as_deref())
        .collect();
    let nodes: Vec<_> = snapshot
        .nodes
        .iter()
        .filter_map(|n| {
            let id = match n.role {
                SemanticRole::Dialog => Some("popup"),
                SemanticRole::Button if n.name.as_deref() == Some("Close") => Some("close"),
                _ => n.automation_id.as_deref(),
            }?;
            if !n.visible && n.role != SemanticRole::ListBoxOption {
                return None;
            }
            let b = n.bounds;
            let role = match n.role {
                SemanticRole::EditableComboBox => Some("combobox"),
                SemanticRole::ListBox => Some("listbox"),
                SemanticRole::ListBoxOption => Some("option"),
                SemanticRole::Separator => Some("separator"),
                SemanticRole::Dialog => Some("dialog"),
                _ => None,
            };
            Some(
                json!({"id":id, "role":role, "selected":n.selected, "disabled":n.disabled,
            "box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}),
            )
        })
        .collect();
    phases.push(json!({
        "phase":phase, "nodes":nodes, "visible":visible, "focus":focus,
        "selected":selected, "active":active,
        "query":input.and_then(|n| match &n.value { Some(AutomationValue::Text(text)) => Some(text), _ => None }),
        "expanded":input.and_then(|n| n.expanded),
        "controls":input.and_then(|n| n.controls.first()).and_then(|id| snapshot.node(*id))
            .and_then(|n| n.automation_id.as_deref()),
        "label":dialog.and_then(|d| d.labelled_by.first().and_then(|id| name(*id))),
        "description":dialog.and_then(|d| d.described_by.first().and_then(|id| name(*id))),
        "modal":dialog.map(|d|d.modal),
        "scroll":if input.is_some() { &reading["scroll"] } else { &Value::Null },
        "events":&reading["events"],
    }));
    if screenshot {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-command-{}-{phase}.png",
            case.key()
        ))?;
    }
    Ok(())
}

async fn exercise(ui: &UiAutomation, case: &Case, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    macro_rules! record {
        ($phase:literal) => {
            record(ui, phases, case, $phase, false).await?
        };
        ($phase:literal, $image:expr) => {
            record(ui, phases, case, $phase, $image).await?
        };
    }
    if case.kind == "dialog" {
        ui.find_by_id("open").await?.click().await?;
        ui.wait_for_id("input").focused(true).await?;
        record!("open", true);
        fill(ui, "memo").await?;
        record!("search", true);
        key(ui, NamedKey::Enter).await?;
        record!("execute");
        if case.close() {
            ui.find_by_name("Close").await?.click().await?;
        } else {
            key(ui, NamedKey::Escape).await?;
        }
        ui.wait_for_id("open").focused(true).await?;
        record!("closed");
        // Without an editor, preserve Base's normal entry target.
        ui.invoke_command("command.omit-input").await?;
        ui.find_by_id("open").await?.click().await?;
        if case.close() {
            ui.wait_for_name("Close").focused(true).await?;
        } else {
            ui.wait_for_role(SemanticRole::Dialog).focused(true).await?;
        }
        key(ui, NamedKey::Escape).await?;
        ui.wait_for_id("open").focused(true).await?;
        return Ok(());
    }
    ui.wait_for_id("input").visible().await?;
    record!("initial", case.kind == "inline");
    ui.find_by_id("input").await?.focus().await?;
    record!("focus", case.kind == "inline");
    if case.kind == "scroll" {
        key(ui, NamedKey::End).await?;
        record!("end", true);
        key(ui, NamedKey::ArrowDown).await?;
        record!("loop");
        chord(ui, ModifiersState::ALT, Key::Named(NamedKey::ArrowDown)).await?;
        record!("group-next");
        key(ui, NamedKey::ArrowUp).await?;
        record!("previous");
        fill(ui, "setting 1").await?;
        record!("filter");
        return Ok(());
    }
    if case.kind == "policy" {
        key(ui, NamedKey::ArrowUp).await?;
        record!("controlled-select");
        fill(ui, "never").await?;
        record!("forced-with-empty", true);
        key(ui, NamedKey::Enter).await?;
        record!("forced-execute");
        ui.invoke_command("command.manual").await?;
        record!("manual-filter");
        ui.move_mouse(point(ui, "calendar").await?).await?;
        record!("pointer-disabled");
        chord(ui, ModifiersState::CONTROL, Key::Character("n".into())).await?;
        record!("vim-disabled");
        fill(ui, "x").await?;
        record!("rejected-query");
        key(ui, NamedKey::ArrowDown).await?;
        record!("rejected-selection");
        return Ok(());
    }
    key(ui, NamedKey::ArrowDown).await?;
    record!("next");
    chord(ui, ModifiersState::ALT, Key::Named(NamedKey::ArrowDown)).await?;
    record!("group-next");
    chord(ui, ModifiersState::CONTROL, Key::Character("n".into())).await?;
    record!("vim-next");
    key(ui, NamedKey::End).await?;
    record!("last");
    key(ui, NamedKey::ArrowDown).await?;
    record!("loop");
    let preferences = point(ui, "preferences").await?;
    ui.move_mouse(preferences).await?;
    record!("hover");
    ui.click(preferences, MouseButton::Left).await?;
    record!("click");
    fill(ui, "cal").await?;
    record!("filter", true);
    key(ui, NamedKey::ArrowDown).await?;
    record!("filtered-next");
    key(ui, NamedKey::Enter).await?;
    record!("execute");
    fill(ui, "").await?;
    record!("clear");
    fill(ui, "draft").await?;
    record!("keyword");
    fill(ui, "zzzz").await?;
    record!("empty", true);
    fill(ui, "").await?;
    ui.invoke_command("command.enable").await?;
    key(ui, NamedKey::Home).await?;
    key(ui, NamedKey::ArrowDown).await?;
    record!("enabled");
    if case.direction == gfx_ui_shadcn::layout_direction::LayoutDirection::Rtl {
        let query = format!("Beginning {}ending", "content ".repeat(16));
        fill(ui, &query).await?;
        record!("overflow-end", true);
        let bounds = ui.find_by_id("input").await?.snapshot().await?.bounds;
        let y = bounds.y + bounds.height * 0.5;
        ui.mouse_down_at((bounds.x + bounds.width * 0.5, y), MouseButton::Left)
            .await?;
        for step in 0..8 {
            ui.move_mouse((2. + (step % 2) as f32, y)).await?;
        }
        ui.mouse_up(MouseButton::Left).await?;
        // Clear the range after revealing the hidden side. Capture plain query text
        // so the comparison cannot mistake a selection background for scrolling.
        ui.click((bounds.x + 12., y), MouseButton::Left).await?;
        record!("overflow-drag", true);
        // Isolate viewport reveal from the renderer's mixed-direction word movement.
        ui.invoke_command("command.query-start").await?;
        key(ui, NamedKey::F8).await?;
        record!("overflow-start", true);
    }
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let mut phases = Vec::new();
    let result = exercise(&ui, &case, &mut phases).await;
    std::fs::write(
        format!("artifacts/native-command-{}.json", case.key()),
        serde_json::to_vec_pretty(&phases)?,
    )?;
    result
}

pub fn verify_scores() -> anyhow::Result<()> {
    let reference: Value =
        serde_json::from_reader(std::fs::File::open("artifacts/browser-command.json")?)?;
    let scores = reference["scores"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing reference scores"))?;
    let mut maximum = 0.0_f64;
    for row in scores {
        let value = row["value"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing command value"))?;
        let search = row["search"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing query"))?;
        let expected = row["score"]
            .as_f64()
            .ok_or_else(|| anyhow::anyhow!("Missing expected score"))?;
        let keywords: Vec<String> = serde_json::from_value(row["keywords"].clone())?;
        let actual = gfx_ui_shadcn::command::default_filter(value, search, &keywords);
        let error = (expected - actual).abs();
        anyhow::ensure!(
            error < 1e-12,
            "cmdk score for {value:?} / {search:?}: browser {expected}, native {actual}"
        );
        maximum = maximum.max(error);
    }
    std::fs::write(
        "artifacts/native-command-scores.json",
        serde_json::to_vec_pretty(&json!({
            "count": scores.len(), "maximum_absolute_error": maximum,
        }))?,
    )?;
    println!(
        "{} cmdk score comparisons, maximum absolute error {maximum:e}",
        scores.len()
    );
    Ok(())
}
