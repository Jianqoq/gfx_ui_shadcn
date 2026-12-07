use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, NamedKey},
    semantics::{AutomationNode, AutomationSnapshot},
};
use serde_json::{Map, Value, json};
use std::time::Duration;

const IDLE: Duration = Duration::from_secs(3);

struct Parts {
    before: String,
    after: String,
    outer: String,
    inner: String,
    first: String,
    last: String,
    action: String,
}

impl Parts {
    fn new(mode: &str) -> Self {
        let outer = format!("{mode}-nested");
        let inner = format!("{outer}-body-cell-0-0-inner");
        Self {
            before: format!("{mode}-keyboard-before"),
            after: format!("{mode}-keyboard-after"),
            first: format!("{inner}-body-cell-0-0-control"),
            last: format!("{inner}-body-cell-3-1-control"),
            action: format!("{outer}-body-cell-4-0-control"),
            outer,
            inner,
        }
    }
}

fn node<'a>(frame: &'a AutomationSnapshot, id: &str) -> anyhow::Result<&'a AutomationNode> {
    let mut matches = frame
        .nodes
        .iter()
        .filter(|node| node.automation_id.as_deref() == Some(id));
    let node = matches
        .next()
        .ok_or_else(|| anyhow::anyhow!("table fixture missing {id}"))?;
    anyhow::ensure!(
        matches.next().is_none(),
        "nested Table fixture repeated {id}"
    );
    Ok(node)
}

fn relative_origin(frame: &AutomationSnapshot, part: &str) -> anyhow::Result<[f32; 2]> {
    let port = node(frame, &format!("{part}-viewport"))?.bounds;
    let table = node(frame, &format!("{part}-table"))?.bounds;
    Ok([table.x - port.x, table.y - port.y])
}

async fn read(
    ui: &UiAutomation,
    parts: &Parts,
    initial: &AutomationSnapshot,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(IDLE).await?;
    let frame = ui.semantics_snapshot().await?;
    let offset = |part| -> anyhow::Result<Value> {
        let [origin_x, origin_y] = relative_origin(initial, part)?;
        let [x, y] = relative_origin(&frame, part)?;
        let rect = node(&frame, &format!("{part}-viewport"))?.bounds;
        Ok(json!({"x": rect.x, "y": rect.y, "offset": [origin_x - x, origin_y - y]}))
    };
    let focus = [
        ("before", &parts.before),
        ("after", &parts.after),
        ("first", &parts.first),
        ("last", &parts.last),
        ("action", &parts.action),
    ]
    .into_iter()
    .find(|(_, id)| node(&frame, id).is_ok_and(|node| node.focused))
    .map(|(name, _)| name);
    let last = node(&frame, &parts.last)?;
    anyhow::ensure!(
        last.id == node(initial, &parts.last)?.id,
        "nested action remounted"
    );
    Ok(json!({
        "inner": offset(&parts.inner)?,
        "outer": offset(&parts.outer)?,
        "focus": focus,
        "expanded": last.expanded == Some(true),
    }))
}

pub async fn run(ui: &UiAutomation, style: &str) -> anyhow::Result<()> {
    ui.wait_for_id("dark-keyboard-before").visible().await?;
    ui.wait_until_idle(IDLE).await?;
    let mut modes = Map::new();
    for mode in ["light", "dark"] {
        let parts = Parts::new(mode);
        let initial = ui.semantics_snapshot().await?;
        let inner = node(&initial, &format!("{}-viewport", parts.inner))?.bounds;
        let outer = node(&initial, &format!("{}-viewport", parts.outer))?.bounds;
        let point = (inner.x + 24.0, inner.y + 26.0);
        let mut trace = Map::new();
        for (axis, horizontal) in [("vertical", false), ("horizontal", true)] {
            for (name, delta) in [
                ("inside", -1.0),
                ("cross-inner-edge", -2.0),
                ("chain-to-parent", -1.0),
            ] {
                ui.move_mouse(point).await?;
                let (x, y) = if horizontal {
                    (delta, 0.0)
                } else {
                    (0.0, delta)
                };
                ui.scroll(x, y).await?;
                trace.insert(format!("{axis}-{name}"), read(ui, &parts, &initial).await?);
            }
            for point in [(outer.x + 300.0, outer.y + 20.0), point] {
                ui.move_mouse(point).await?;
                ui.scroll(100.0, 100.0).await?;
                ui.wait_until_idle(IDLE).await?;
            }
        }
        ui.find_by_id(&parts.before).await?.focus().await?;
        for (name, key, backwards) in [
            ("tab-first", NamedKey::Tab, false),
            ("tab-last", NamedKey::Tab, false),
            ("activate-last", NamedKey::Space, false),
            ("tab-outer", NamedKey::Tab, false),
            ("tab-after", NamedKey::Tab, false),
            ("backtab-outer", NamedKey::Tab, true),
            ("backtab-inner", NamedKey::Tab, true),
            ("arrow-down-at-inner-edge", NamedKey::ArrowDown, false),
            ("arrow-up-in-inner", NamedKey::ArrowUp, false),
        ] {
            if backwards {
                ui.set_modifiers(ModifiersState::SHIFT).await?;
            }
            let pressed = ui.press_key(Key::Named(key)).await;
            if backwards {
                ui.set_modifiers(ModifiersState::empty()).await?;
            }
            pressed?;
            trace.insert(name.to_owned(), read(ui, &parts, &initial).await?);
        }
        modes.insert(mode.to_owned(), json!({"trace": trace}));
    }
    std::fs::write(
        format!("artifacts/native-table-nested-scroll-{style}.json"),
        serde_json::to_string_pretty(&modes)?,
    )?;
    Ok(())
}
