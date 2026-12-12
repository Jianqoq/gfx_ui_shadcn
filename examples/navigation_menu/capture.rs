use super::{Case, scene::EVENTS};
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        automation::UiAutomation,
        input::{Key, ModifiersState, MouseButton, NamedKey},
    },
    navigation_menu::Orientation,
};
use serde_json::{Value, json};
use std::time::Duration;

async fn key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    Ok(ui.press_key(Key::Named(key)).await?)
}
async fn chord(
    ui: &UiAutomation,
    modifiers: ModifiersState,
    arrow: NamedKey,
) -> anyhow::Result<()> {
    ui.set_modifiers(modifiers).await?;
    key(ui, arrow).await?;
    Ok(ui.set_modifiers(ModifiersState::empty()).await?)
}
async fn point(ui: &UiAutomation, id: &str) -> anyhow::Result<(f32, f32)> {
    ui.find_by_id(id)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .ok_or_else(|| anyhow::anyhow!("missing navigation target {id}"))
}
async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let focus = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    let nodes: Vec<_> = snapshot.nodes.iter().filter_map(|node| {
        let id = node.automation_id.as_deref()?;
        let b = node.bounds;
        Some(json!({
            "id":id, "role":format!("{:?}",node.role), "expanded":node.expanded,
            "current":node.current_page, "disabled":node.disabled, "visible":node.visible,
            "focusable":node.focusable, "invokable":node.invokable,
            "controls":node.controls.first().and_then(|id|snapshot.node(*id)).and_then(|n|n.automation_id.as_deref()),
            "box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},
        }))
    }).collect();
    phases.push(json!({ "phase":phase, "focus":focus, "nodes":nodes,
        "events":&*EVENTS.lock().expect("navigation journal"),
    }));
    if case.direction == Direction::Ltr
        && case.orientation == Orientation::Horizontal
        && !case.edge
        && matches!(phase, "closed" | "keyboard-open" | "hover-switch")
    {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-navigation-menu-{}-{}-{phase}.png",
            case.style, case.mode
        ))?;
    }
    Ok(())
}

async fn exercise(ui: &UiAutomation, case: &Case, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    ui.wait_for_id("explore").visible().await?;
    let vertical = case.orientation == Orientation::Vertical;
    let rtl = case.direction == Direction::Rtl;
    let next = if vertical {
        NamedKey::ArrowDown
    } else if rtl {
        NamedKey::ArrowLeft
    } else {
        NamedKey::ArrowRight
    };
    let previous = if vertical {
        NamedKey::ArrowUp
    } else if rtl {
        NamedKey::ArrowRight
    } else {
        NamedKey::ArrowLeft
    };
    let open = if vertical {
        NamedKey::ArrowRight
    } else {
        NamedKey::ArrowDown
    };
    record(ui, phases, case, "closed").await?;
    ui.find_by_id("before").await?.focus().await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "tab").await?;
    chord(ui, ModifiersState::SHIFT, next).await?;
    record(ui, phases, case, "modified-list").await?;
    anyhow::ensure!(
        ui.find_by_id("explore").await?.is_focused().await?,
        "Shift+{next:?} moved list focus"
    );
    for phase in ["next", "skip-disabled", "no-wrap"] {
        key(ui, next).await?;
        record(ui, phases, case, phase).await?;
    }
    key(ui, NamedKey::Home).await?;
    record(ui, phases, case, "home").await?;
    key(ui, previous).await?;
    key(ui, previous).await?;
    key(ui, open).await?;
    check_settled_focus(ui, "overview").await?;
    record(ui, phases, case, "keyboard-open").await?;
    key(ui, NamedKey::ArrowDown).await?;
    record(ui, phases, case, "content-next").await?;
    key(ui, NamedKey::Escape).await?;
    record(ui, phases, case, "escape").await?;
    key(ui, NamedKey::Tab).await?;
    record(ui, phases, case, "tab-next-trigger").await?;
    chord(ui, ModifiersState::SHIFT, open).await?;
    check_settled_focus(ui, "start").await?;
    record(ui, phases, case, "guide-keyboard-open").await?;
    for (phase, modifiers) in [
        ("content-shift", ModifiersState::SHIFT),
        ("content-control", ModifiersState::CONTROL),
        ("content-alt", ModifiersState::ALT),
        ("content-meta", ModifiersState::SUPER),
    ] {
        chord(ui, modifiers, NamedKey::ArrowDown).await?;
        record(ui, phases, case, phase).await?;
        anyhow::ensure!(
            ui.find_by_id("start").await?.is_focused().await?,
            "{phase} moved link focus"
        );
    }
    let (left, right) = (NamedKey::ArrowLeft, NamedKey::ArrowRight);
    for (phase, arrow, focus) in [
        ("content-wrap-up", NamedKey::ArrowUp, "examples"),
        ("content-wrap-down", NamedKey::ArrowDown, "start"),
        (
            "content-wrap-back",
            if rtl { right } else { left },
            "examples",
        ),
        (
            "content-wrap-forward",
            if rtl { left } else { right },
            "start",
        ),
    ] {
        key(ui, arrow).await?;
        record(ui, phases, case, phase).await?;
        anyhow::ensure!(
            ui.find_by_id(focus).await?.is_focused().await?,
            "{phase} expected {focus}"
        );
    }
    chord(ui, ModifiersState::SHIFT, NamedKey::Tab).await?;
    record(ui, phases, case, "back-to-trigger").await?;
    for phase in [
        "tab-into-popup",
        "tab-second-link",
        "tab-third-link",
        "tab-next-item",
    ] {
        key(ui, NamedKey::Tab).await?;
        record(ui, phases, case, phase).await?;
    }
    ui.find_by_id("after").await?.focus().await?;
    record(ui, phases, case, "focus-out").await?;
    let explore = point(ui, "explore").await?;
    ui.move_mouse(explore).await?;
    ui.wait_for_id("overview").visible().await?;
    record(ui, phases, case, "hover-open").await?;
    if !vertical {
        ui.click(explore, MouseButton::Left).await?;
        record(ui, phases, case, "patient-click").await?;
        let guide = point(ui, "guides").await?;
        ui.move_mouse(guide).await?;
        check_settled_focus(ui, "start").await?;
        record(ui, phases, case, "hover-switch").await?;
        ui.move_mouse((guide.0, guide.1 + 22.0)).await?;
        ui.move_mouse(point(ui, "start").await?).await?;
        record(ui, phases, case, "hover-bridge").await?;
        ui.click(point(ui, "releases").await?, MouseButton::Left)
            .await?;
        record(ui, phases, case, "link-stays-open").await?;
        ui.click(point(ui, "examples").await?, MouseButton::Left)
            .await?;
        record(ui, phases, case, "link-closes").await?;
        ui.move_mouse(explore).await?;
        ui.wait_for_id("overview").visible().await?;
        ui.invoke_command("navigation.grow").await?;
        record(ui, phases, case, "content-resized").await?;
        ui.click(point(ui, "after").await?, MouseButton::Left)
            .await?;
        record(ui, phases, case, "outside-press").await?;
    }
    Ok(())
}

async fn check_settled_focus(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    // Opening keys queue a dynamic child mount before the new panel can receive focus.
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.wait_for_id(id).focused(true).await?;
    Ok(())
}

async fn scoped_direction(ui: &UiAutomation, case: &Case) -> anyhow::Result<()> {
    ui.wait_for_id("explore").visible().await?;
    let initial = ui.find_by_id("explore").await?.snapshot().await?.id;
    ui.find_by_id("explore").await?.focus().await?;
    if case.orientation == Orientation::Horizontal {
        key(ui, NamedKey::ArrowLeft).await?;
        check_settled_focus(ui, "guides").await?;
        key(ui, NamedKey::ArrowRight).await?;
        check_settled_focus(ui, "explore").await?;
        key(ui, NamedKey::ArrowDown).await?;
    } else {
        key(ui, NamedKey::ArrowRight).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        anyhow::ensure!(
            !ui.find_by_id("explore")
                .await?
                .snapshot()
                .await?
                .expanded
                .unwrap_or_default(),
            "the LTR arrow opened the RTL trigger"
        );
        key(ui, NamedKey::ArrowLeft).await?;
    }
    check_settled_focus(ui, "overview").await?;
    key(ui, NamedKey::ArrowLeft).await?;
    check_settled_focus(ui, "details").await?;
    key(ui, NamedKey::ArrowRight).await?;
    check_settled_focus(ui, "overview").await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-navigation-menu-{}.png",
        case.key()
    ))?;
    key(ui, NamedKey::Escape).await?;
    check_settled_focus(ui, "explore").await?;
    if case.orientation == Orientation::Vertical {
        ui.invoke_command("navigation.flip-direction").await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        key(ui, NamedKey::ArrowLeft).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        anyhow::ensure!(
            !ui.find_by_id("explore")
                .await?
                .snapshot()
                .await?
                .expanded
                .unwrap_or_default(),
            "the old direction still opens the trigger"
        );
        key(ui, NamedKey::ArrowRight).await?;
        check_settled_focus(ui, "overview").await?;
    }
    assert_eq!(
        ui.find_by_id("explore").await?.snapshot().await?.id,
        initial
    );
    println!(
        "{}: list, trigger and portaled content directions passed",
        case.key()
    );
    Ok(())
}

async fn controlled_focus(ui: &UiAutomation, case: &Case) -> anyhow::Result<()> {
    let arrow = match (case.orientation, case.direction) {
        (Orientation::Horizontal, _) => NamedKey::ArrowDown,
        (Orientation::Vertical, Direction::Ltr) => NamedKey::ArrowRight,
        (Orientation::Vertical, Direction::Rtl) => NamedKey::ArrowLeft,
    };
    for open in [arrow, NamedKey::Enter, NamedKey::Space] {
        let trigger = ui.find_by_id("explore").await?;
        trigger.focus().await?;
        key(ui, open).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        assert_eq!(trigger.snapshot().await?.expanded, Some(false), "{open:?}");
        assert!(trigger.is_focused().await?, "{open:?}");

        ui.invoke_command("navigation.commit").await?;
        ui.wait_for_id("overview").visible().await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        anyhow::ensure!(
            ui.find_by_id("overview").await?.is_focused().await?,
            "{open:?}: first link must receive focus when the controlled value commits"
        );

        key(ui, NamedKey::Escape).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        assert_eq!(trigger.snapshot().await?.expanded, Some(true), "{open:?}");
        ui.invoke_command("navigation.commit").await?;
        ui.wait_for_id("explore").expanded(false).await?;
    }
    ui.find_by_id("explore").await?.focus().await?;
    key(ui, arrow).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.find_by_id("guides").await?.focus().await?;
    ui.invoke_command("navigation.commit").await?;
    check_settled_focus(ui, "overview").await?;
    println!(
        "{}: deferred Arrow, Enter, Space, and intervening focus passed",
        case.key()
    );
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    if case.controlled_focus {
        return controlled_focus(&ui, &case).await;
    }
    if case.scoped_direction {
        return scoped_direction(&ui, &case).await;
    }
    let mut phases = Vec::new();
    let result = exercise(&ui, &case, &mut phases).await;
    std::fs::write(
        format!("artifacts/native-navigation-menu-{}.json", case.key()),
        serde_json::to_vec_pretty(&phases)?,
    )?;
    result
}
