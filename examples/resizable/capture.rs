use super::{Case, scene::READING};
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, ModifiersState, MouseButton, NamedKey},
        semantics::{AutomationValue, SemanticOrientation, SemanticRole},
    },
    resizable::ResizableOrientation,
};
use serde_json::{Value, json};
use std::time::Duration;

async fn key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    Ok(ui.press_key(Key::Named(key)).await?)
}
async fn point(ui: &UiAutomation, id: &str) -> anyhow::Result<(f32, f32)> {
    ui.find_by_id(id)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .ok_or_else(|| anyhow::anyhow!("missing splitter {id}"))
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("resizable.read").await?;
    let reading = READING
        .lock()
        .unwrap()
        .take()
        .expect("native layout reading");
    let snapshot = ui.semantics_snapshot().await?;
    let focus = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    let nodes: Vec<_> = snapshot.nodes.iter().filter_map(|node| {
        let id = node.automation_id.as_deref()?;
        let bounds = node.bounds;
        let orientation = node.orientation.map(|orientation| match orientation {
            SemanticOrientation::Horizontal => "horizontal",
            SemanticOrientation::Vertical => "vertical",
        });
        let value = match node.value {
            Some(AutomationValue::Number(value)) => Some(value),
            _ => None,
        };
        Some(json!({
            "id":id,
            "role": (node.role == SemanticRole::Splitter).then_some("separator"),
            "orientation":orientation, "value":value, "focusable":node.focusable,
            "min":node.numeric_range.map(|range| range.min()), "max":node.numeric_range.map(|range| range.max()),
            "controls":node.controls.first().and_then(|id| snapshot.node(*id)).and_then(|n|n.automation_id.as_deref()),
            "box":{"x":bounds.x,"y":bounds.y,"width":bounds.width,"height":bounds.height}
        }))
    }).collect();
    let mut reading = reading.as_object().unwrap().clone();
    reading.insert("phase".into(), json!(phase));
    reading.insert("nodes".into(), json!(nodes));
    reading.insert("focus".into(), json!(focus));
    phases.push(reading.into());
    if !case.edges && case.direction == Direction::Ltr && matches!(phase, "initial" | "tab") {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-resizable-{}-{}-{}-{phase}.png",
            case.style,
            case.mode,
            case.axis()
        ))?;
    }
    Ok(())
}

async fn exercise(ui: &UiAutomation, case: &Case, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    ui.wait_for_id("primary").visible().await?;
    let vertical = case.orientation == ResizableOrientation::Vertical;
    let rtl = case.direction == Direction::Rtl;
    let axis_key = if vertical {
        NamedKey::ArrowDown
    } else {
        NamedKey::ArrowRight
    };
    let offset = |(x, y), delta| {
        if vertical {
            (x, y + delta)
        } else {
            (x + delta, y)
        }
    };
    record(ui, phases, case, "initial").await?;
    if case.edges {
        let a = ui.find_by_id("primary").await?.snapshot().await?.bounds;
        let p = (a.x + a.width, a.y + 46.);
        ui.mouse_down_at(p, MouseButton::Left).await?;
        for i in 1..=3 {
            ui.move_mouse(offset(p, 31. * i as f32 / 3.)).await?;
        }
        record(ui, phases, case, "implicit-drag").await?;
        ui.mouse_up(MouseButton::Left).await?;
        record(ui, phases, case, "implicit-commit").await?;
        let b = ui.find_by_id("middle").await?.snapshot().await?.bounds;
        let edge = (b.x + b.width, b.y + 46.);
        ui.drag(edge, offset(edge, -42.), 4).await?;
        return record(ui, phases, case, "static-edge").await;
    }
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "tab").await?;
    key(ui, NamedKey::PageDown).await?;
    key(ui, NamedKey::PageUp).await?;
    key(ui, NamedKey::Space).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    key(ui, NamedKey::Space).await?;
    record(ui, phases, case, "parent-navigation").await?;
    for (phase, input) in [
        ("veto-end", NamedKey::End),
        ("veto-enter", NamedKey::Enter),
        ("veto-f6", NamedKey::F6),
    ] {
        key(ui, input).await?;
        record(ui, phases, case, phase).await?;
    }
    ui.set_modifiers(ModifiersState::empty()).await?;
    key(
        ui,
        if vertical {
            NamedKey::ArrowRight
        } else {
            NamedKey::ArrowDown
        },
    )
    .await?;
    record(ui, phases, case, "cross-arrow").await?;
    key(ui, axis_key).await?;
    record(ui, phases, case, "arrow").await?;
    key(ui, NamedKey::F6).await?;
    record(ui, phases, case, "f6").await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    key(ui, NamedKey::F6).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    key(ui, NamedKey::Home).await?;
    record(ui, phases, case, "home").await?;
    key(ui, NamedKey::End).await?;
    record(ui, phases, case, "end").await?;
    if !rtl {
        key(ui, NamedKey::Enter).await?;
        record(ui, phases, case, "collapse").await?;
        key(ui, NamedKey::Enter).await?;
        record(ui, phases, case, "expand").await?;
    }
    let p = offset(point(ui, "first").await?, 4.);
    ui.move_mouse(p).await?;
    record(ui, phases, case, "hover-expanded-hit").await?;
    ui.mouse_down(MouseButton::Left).await?;
    ui.move_mouse(offset(p, -24.)).await?;
    record(ui, phases, case, "drag").await?;
    ui.move_mouse(offset(p, 17.)).await?;
    record(ui, phases, case, "reverse-drag").await?;
    ui.mouse_up(MouseButton::Left).await?;
    record(ui, phases, case, "commit").await?;
    let first = point(ui, "first").await?;
    for _ in 0..2 {
        ui.click(first, MouseButton::Left).await?;
    }
    record(ui, phases, case, "double-click-reset").await?;
    for (command, phase) in [
        ("resizable.wide", "window-resize"),
        ("resizable.pixels", "imperative-pixels"),
        ("resizable.layout", "imperative-layout"),
    ] {
        ui.invoke_command(command).await?;
        record(ui, phases, case, phase).await?;
    }
    ui.invoke_command("resizable.disable").await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    key(ui, axis_key).await?;
    key(ui, NamedKey::Home).await?;
    key(ui, NamedKey::End).await?;
    record(ui, phases, case, "disabled").await?;
    ui.invoke_command("resizable.enable").await?;
    ui.invoke_command("resizable.remove").await?;
    record(ui, phases, case, "removed").await?;
    ui.invoke_command("resizable.restore").await?;
    record(ui, phases, case, "restored").await?;
    let splitter = ui.find_by_id("first").await?;
    let original = splitter.snapshot().await?;
    let Some(AutomationValue::Number(value)) = original.value else {
        anyhow::bail!("splitter did not expose a numeric value");
    };
    let max = original.numeric_range.expect("splitter range").max();
    let next = if value < max - 1. {
        value + 1.
    } else {
        value - 1.
    };
    splitter.set_value(AutomationValue::Number(next)).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let Some(AutomationValue::Number(actual)) = splitter.snapshot().await?.value else {
        anyhow::bail!("splitter lost its numeric value");
    };
    anyhow::ensure!(
        (actual - next).abs() < 0.001,
        "native semantic resize changed {value} to {actual}, expected {next}"
    );
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let mut phases = Vec::new();
    let result = exercise(&ui, &case, &mut phases).await;
    std::fs::write(
        format!("artifacts/native-resizable-{}.json", case.key()),
        serde_json::to_vec_pretty(&phases)?,
    )?;
    result
}
