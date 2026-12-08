use super::{Case, scene::READING};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, NamedKey},
    semantics::{AutomationValue, SemanticRole},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, time::Duration};

async fn key(ui: &UiAutomation, key: NamedKey) -> anyhow::Result<()> {
    ui.press_key(Key::Named(key)).await?;
    Ok(())
}
async fn focus(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    ui.find_by_id(id).await?.focus().await?;
    ui.wait_for_id(id).focused(true).await?;
    Ok(())
}
async fn click(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    ui.find_by_id(id).await?.click().await?;
    Ok(())
}

async fn assert_caption_status(ui: &UiAutomation, name: &str) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let caption = snapshot
        .unique_node_by_automation_id("month-0.caption")
        .unwrap();
    let statuses: Vec<_> = caption
        .children
        .iter()
        .filter_map(|&id| snapshot.node(id))
        .filter(|node| node.role == SemanticRole::Status && node.visible)
        .map(|node| node.name.as_deref())
        .collect();
    anyhow::ensure!(
        statuses == [Some(name)],
        "unexpected caption statuses: {statuses:?}"
    );
    Ok(())
}

async fn assert_trigger_paint(ui: &UiAutomation, id: &str, color: [u8; 3]) -> anyhow::Result<()> {
    let rect = ui.find_by_id(id).await?.snapshot().await?.bounds;
    let image = ui
        .screenshot_logical((
            rect.x as u32,
            rect.y as u32,
            rect.width.ceil() as u32,
            rect.height.ceil() as u32,
        ))
        .await?;
    anyhow::ensure!(
        image.rgba8().as_chunks::<4>().0.iter().any(|rgba| {
            rgba[..3]
                .iter()
                .zip(color)
                .all(|(&actual, expected)| actual.abs_diff(expected) < 8)
        }),
        "authored Calendar selector {id} did not paint {color:?}",
    );
    Ok(())
}
async fn assert_tab_target(ui: &UiAutomation, expected: &str) -> anyhow::Result<()> {
    key(ui, NamedKey::Tab).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let actual = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    anyhow::ensure!(
        actual == Some(expected),
        "Calendar Tab expected {expected}, got {actual:?}"
    );
    Ok(())
}

async fn assert_after_caption_order(ui: &UiAutomation, two_months: bool) -> anyhow::Result<()> {
    // DayPicker renders the navigation after the final caption and before its date grid.
    let order: &[_] = if two_months {
        &[
            "month-0.month-dropdown",
            "month-0.year-dropdown",
            "month-0.day-2025-10-15",
            "month-1.month-dropdown",
            "month-1.year-dropdown",
            "previous",
            "next",
        ]
    } else {
        &[
            "month-0.month-dropdown",
            "month-0.year-dropdown",
            "previous",
            "next",
            "month-0.day-2025-10-15",
        ]
    };
    focus(ui, order[0]).await?;
    for expected in &order[1..] {
        assert_tab_target(ui, expected).await?;
    }
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    for expected in order[..order.len() - 1].iter().rev() {
        assert_tab_target(ui, expected).await?;
    }
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}

async fn choose(ui: &UiAutomation, id: &str, name: &str) -> anyhow::Result<Value> {
    let options = open_options(ui, id, name, None).await?;
    ui.find_by_name(name).await?.click().await?;
    Ok(options)
}

async fn open_options(
    ui: &UiAutomation,
    id: &str,
    name: &str,
    expected_selected: Option<&str>,
) -> anyhow::Result<Value> {
    click(ui, id).await?;
    ui.wait_for_name(name).visible().await?;
    let snapshot = ui.semantics_snapshot().await?;
    let owner = snapshot.unique_node_by_automation_id(id).unwrap();
    let popup = owner
        .children
        .iter()
        .filter_map(|&id| snapshot.node(id))
        .find(|node| node.role == SemanticRole::MenuListPopup)
        .unwrap();
    if let Some(expected) = expected_selected {
        let selected: Vec<_> = popup
            .children
            .iter()
            .filter_map(|&id| snapshot.node(id))
            .filter(|node| node.selected == Some(true))
            .map(|node| node.name.as_deref())
            .collect();
        anyhow::ensure!(
            selected == [Some(expected)],
            "expected {expected}, got {selected:?}"
        );
    }
    let choices = popup
        .children
        .iter()
        .filter_map(|&id| snapshot.node(id))
        .map(|node| json!([node.name, node.disabled]))
        .collect::<Vec<_>>();
    Ok(json!(choices))
}

async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
    screenshot: bool,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("calendar.read").await?;
    let reading = READING
        .lock()
        .unwrap()
        .take()
        .expect("native calendar reading");
    let snapshot = ui.semantics_snapshot().await?;
    let visible_cells: BTreeSet<_> = snapshot
        .nodes
        .iter()
        .filter(|node| node.visible && node.role == SemanticRole::GridCell)
        .filter_map(|node| node.automation_id.as_deref())
        .collect();
    let reported_cells: BTreeSet<_> = reading["gridCellIds"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    anyhow::ensure!(
        visible_cells == reported_cells,
        "Calendar grid data disagrees with the native visible cells"
    );
    let focused = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.as_deref());
    let nodes: Vec<_> = snapshot.nodes.iter().filter_map(|n| {
        let id = n.automation_id.as_deref()?;
        if !n.visible {
            return None;
        }
        let bounds = n.bounds;
        let value = match n.value.as_ref() {
            Some(AutomationValue::Text(text)) => Some(text.as_str()),
            _ => None,
        };
        Some(json!({
            "id":id, "name":n.name, "value":value, "selected":n.selected, "disabled":n.disabled,
            "role":format!("{:?}", n.role), "box":{"x":bounds.x,"y":bounds.y,"width":bounds.width,"height":bounds.height},
        }))
    }).collect();
    anyhow::ensure!(
        snapshot
            .nodes
            .iter()
            .any(|n| n.role == SemanticRole::Grid && n.visible),
        "Calendar grid missing"
    );
    phases.push(json!({"phase":phase, "nodes":nodes, "focus":focused, "state":reading}));
    if screenshot {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-calendar-{}-{phase}.png",
            case.key()
        ))?;
    }
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let mut phases = Vec::new();
    macro_rules! record {
        ($phase:literal, $image:expr) => {
            record(&ui, &mut phases, &case, $phase, $image).await?
        };
    }
    ui.wait_for_id("month-0.grid").visible().await?;
    if case.kind == "rtl" {
        ui.wait_for_id("month-1.day-2026-01-13")
            .focused(true)
            .await?;
    }
    record!("initial", true);
    match case.kind.as_str() {
        "custom-dropdown" => {
            let month = "month-0.month-dropdown";
            let year = "month-0.year-dropdown";
            let first_month = ui.find_by_id(month).await?.snapshot().await?;
            let first_year = ui.find_by_id(year).await?.snapshot().await?;
            anyhow::ensure!(first_month.name.as_deref() == Some("Choose the Month"));
            anyhow::ensure!(first_year.name.as_deref() == Some("Choose the Year"));
            assert_trigger_paint(&ui, "month-0.month-dropdown-frame", [14, 146, 93]).await?;
            assert_trigger_paint(&ui, "month-0.year-dropdown-frame", [36, 123, 236]).await?;
            choose(&ui, month, "Nov").await?;
            assert_caption_status(&ui, "November 2025").await?;
            assert_trigger_paint(&ui, "month-0.month-dropdown-frame", [205, 59, 102]).await?;
            choose(&ui, year, "2026").await?;
            assert_caption_status(&ui, "November 2026").await?;
            anyhow::ensure!(ui.find_by_id(month).await?.snapshot().await?.id == first_month.id);
            anyhow::ensure!(ui.find_by_id(year).await?.snapshot().await?.id == first_year.id);
            record!("custom-selectors", true);
        }
        "reporting-periods" => {
            assert_caption_status(&ui, "Period 11 2025").await?;
            let options = open_options(&ui, "month-0.month-dropdown", "P13 2025", None).await?;
            let options = options.as_array().unwrap();
            anyhow::ensure!(options.len() == 13);
            anyhow::ensure!(options[12] == json!(["P13 2025", false]));
            key(&ui, NamedKey::End).await?;
            key(&ui, NamedKey::Enter).await?;
            assert_caption_status(&ui, "Period 13 2025").await?;
            record!("period-thirteen", true);
            anyhow::ensure!(phases.last().unwrap()["state"]["month"] == "2025-12-03");
            choose(&ui, "month-0.year-dropdown", "2026").await?;
            assert_caption_status(&ui, "Period 13 2026").await?;
            let options =
                open_options(&ui, "month-0.month-dropdown", "P12 2026", Some("P13 2026")).await?;
            let options = options.as_array().unwrap();
            anyhow::ensure!(options.len() == 13);
            anyhow::ensure!(options[0] == json!(["P01 2026", false]));
            anyhow::ensure!(options[12] == json!(["P13 2026", false]));
            key(&ui, NamedKey::End).await?;
            key(&ui, NamedKey::ArrowUp).await?;
            key(&ui, NamedKey::Enter).await?;
            assert_caption_status(&ui, "Period 12 2026").await?;
            record!("another-year", true);
            anyhow::ensure!(phases.last().unwrap()["state"]["month"] == "2026-11-05");
        }
        "billing-periods" => {
            assert_caption_status(&ui, "October 2025").await?;
            anyhow::ensure!(phases[0]["state"]["month"] == "2025-10-26");
            let today = ui
                .find_by_id("month-0.day-2025-11-04")
                .await?
                .snapshot()
                .await?;
            anyhow::ensure!(today.name.as_deref() == Some("Today, Tuesday, November 4th, 2025"));
            choose(&ui, "month-0.month-dropdown", "Nov").await?;
            assert_caption_status(&ui, "November 2025").await?;
            click(&ui, "month-0.day-2025-11-29").await?;
            click(&ui, "month-0.day-2025-12-01").await?;
            record!("billing-range", true);
            let reading = &phases.last().unwrap()["state"];
            anyhow::ensure!(reading["month"] == "2025-11-26");
            anyhow::ensure!(reading["selected"] == json!(["2025-11-29", "2025-12-01"]));
            choose(&ui, "month-0.year-dropdown", "2026").await?;
            assert_caption_status(&ui, "November 2026").await?;
            record!("billing-year", true);
            anyhow::ensure!(phases.last().unwrap()["state"]["month"] == "2026-11-26");
        }
        "arithmetic" => {
            let week = ui
                .find_by_id("month-0.week-0.number")
                .await?
                .snapshot()
                .await?;
            anyhow::ensure!(week.name.as_deref() == Some("Week 140"));
            focus(&ui, "month-0.day-2025-10-15").await?;
            key(&ui, NamedKey::ArrowDown).await?;
            ui.wait_for_id("month-0.day-2025-10-22")
                .focused(true)
                .await?;
            ui.set_modifiers(ModifiersState::SHIFT).await?;
            key(&ui, NamedKey::ArrowDown).await?;
            ui.set_modifiers(ModifiersState::empty()).await?;
            ui.wait_for_id("month-0.day-2027-10-22")
                .focused(true)
                .await?;
            assert_caption_status(&ui, "October 2027").await?;
            record!("year-cycle", true);
            key(&ui, NamedKey::PageDown).await?;
            ui.wait_for_id("month-0.day-2027-11-22")
                .focused(true)
                .await?;
            assert_caption_status(&ui, "November 2027").await?;
            key(&ui, NamedKey::Enter).await?;
            anyhow::ensure!(
                ui.find_by_id("month-0.cell-2027-11-22")
                    .await?
                    .snapshot()
                    .await?
                    .selected
                    == Some(true)
            );
            record!("month-and-selection", true);
        }
        "numerals-arab" | "numerals-deva" => {
            let (year, day, next_year) = if case.kind == "numerals-arab" {
                ("٢٠٢٥", "١٥", "٢٠٢٦")
            } else {
                ("२०२५", "१५", "२०२६")
            };
            assert_caption_status(&ui, &format!("October {year}")).await?;
            let today = ui
                .find_by_id("month-0.day-2025-10-15")
                .await?
                .snapshot()
                .await?;
            let expected = format!("Today, Wednesday, October {day}th, {year}");
            anyhow::ensure!(today.name.as_deref() == Some(expected.as_str()));
            let week = ui
                .find_by_id("month-0.week-0.number")
                .await?
                .snapshot()
                .await?;
            anyhow::ensure!(week.name.as_deref() == Some("Week 40"));
            choose(&ui, "month-0.year-dropdown", next_year).await?;
            assert_caption_status(&ui, &format!("February {next_year}")).await?;
            choose(&ui, "month-0.month-dropdown", "Jan").await?;
            assert_caption_status(&ui, &format!("January {next_year}")).await?;
            record!("localized-navigation", true);
        }
        "grid-actions" => {
            ui.invoke_command("calendar.focus-cell").await?;
            ui.wait_for_id("month-0.day-2025-10-01")
                .focused(true)
                .await?;
            record!("focus", true);
            ui.invoke_command("calendar.select-cell").await?;
            record!("select", true);
            let state = &phases.last().unwrap()["state"];
            anyhow::ensure!(
                state["events"].as_array().unwrap().iter().any(|event| {
                    event == &json!(["cell-activation", "2025-10-01", "2025-09-01"])
                }),
                "Calendar selected the wrong displayed instance"
            );
            anyhow::ensure!(
                ui.find_by_id("month-0.cell-2025-10-01")
                    .await?
                    .snapshot()
                    .await?
                    .selected
                    == Some(true)
            );
        }
        "custom-passive" => {
            let initial = ui.semantics_snapshot().await?;
            let heading = initial
                .unique_node_by_automation_id("month-0.weekday-1")
                .unwrap();
            anyhow::ensure!(
                heading.role == SemanticRole::ColumnHeader
                    && heading.name.as_deref() == Some("Sunday")
            );
            let cell = initial
                .unique_node_by_automation_id("month-0.cell-2025-10-20")
                .unwrap();
            anyhow::ensure!(cell.role == SemanticRole::GridCell && !cell.focusable);
            anyhow::ensure!(
                initial
                    .unique_node_by_automation_id("month-0.cell-2025-10-09")
                    .is_none()
            );
            click(&ui, "next").await?;
            ui.wait_for_id("month-0.cell-2025-11-20").visible().await?;
            record!("next", true);
        }
        "keys" => {
            focus(&ui, "month-0.day-2025-10-15").await?;
            key(&ui, NamedKey::ArrowRight).await?;
            ui.wait_for_id("month-0.day-2025-10-16")
                .focused(true)
                .await?;
            ui.set_modifiers(ModifiersState::SHIFT).await?;
            key(&ui, NamedKey::ArrowRight).await?;
            ui.set_modifiers(ModifiersState::empty()).await?;
            ui.wait_for_id("month-0.day-2025-11-16")
                .focused(true)
                .await?;
            key(&ui, NamedKey::F2).await?;
            key(&ui, NamedKey::Enter).await?;
            record!("keys", false);
            let state = &phases.last().unwrap()["state"];
            let events = state["events"].as_array().unwrap();
            let keys: Vec<_> = events
                .iter()
                .filter(|event| event[0] == "key")
                .cloned()
                .collect();
            anyhow::ensure!(
                json!(keys)
                    == json!([
                        ["key", "2025-10-15", "Named(ArrowRight)", false, false],
                        ["key", "2025-10-16", "Named(ArrowRight)", true, false],
                        ["key", "2025-11-16", "Named(F2)", false, false],
                        ["key", "2025-11-16", "Named(Enter)", false, false]
                    ]),
                "Unexpected date key events: {events:?}"
            );
            anyhow::ensure!(
                events
                    .iter()
                    .all(|event| event[0] != "parent-key" || event[1] != "Named(ArrowRight)"),
                "Calendar navigation key escaped to its parent: {events:?}"
            );
            anyhow::ensure!(
                ui.find_by_id("month-0.cell-2025-11-16")
                    .await?
                    .snapshot()
                    .await?
                    .selected
                    != Some(true),
                "The key observer's cancellation did not prevent Enter selection"
            );
        }
        "custom-caption-week" => {
            assert_caption_status(&ui, "October 2025").await?;
            click(&ui, "next").await?;
            ui.wait_for_id("month-0.day-2025-11-15").visible().await?;
            assert_caption_status(&ui, "November 2025").await?;
            record!("next", true);
        }
        "custom-days" => {
            click(&ui, "month-0.day-2025-10-20").await?;
            anyhow::ensure!(
                ui.find_by_id("month-0.cell-2025-10-20")
                    .await?
                    .snapshot()
                    .await?
                    .selected
                    == Some(true)
            );
            record!("selected", true);
            key(&ui, NamedKey::PageDown).await?;
            ui.wait_for_id("month-0.day-2025-11-20")
                .focused(true)
                .await?;
            record!("next-month", true);
        }
        "custom-footer" => {
            ui.wait_for_name("Market closed").visible().await?;
            click(&ui, "next").await?;
            ui.wait_for_name("Market open").visible().await?;
            record!("footer-update", true);
            ui.invoke_command("calendar.clear-footer").await?;
            ui.wait_for_name("Exchange calendar").visible().await?;
            record!("footer-fallback", true);
        }
        "custom-icons" | "custom-icons-rtl" => {
            click(&ui, "next").await?;
            ui.wait_for_id("month-0.day-2025-11-15").visible().await?;
            click(&ui, "previous").await?;
            ui.wait_for_id("month-0.day-2025-10-15").visible().await?;
            choose(&ui, "month-0.month-dropdown", "Sep").await?;
            ui.wait_for_id("month-0.day-2025-09-15").visible().await?;
            record!("month", true);
        }
        "custom" => {
            focus(&ui, "month-0.day-2025-10-20").await?;
            key(&ui, NamedKey::Enter).await?;
            anyhow::ensure!(
                ui.find_by_id("month-0.cell-2025-10-20")
                    .await?
                    .snapshot()
                    .await?
                    .selected
                    == Some(true)
            );
            record!("selected", true);
        }
        "single" => {
            focus(&ui, "month-0.day-2025-10-20").await?;
            record!("selected-focus", false);
            key(&ui, NamedKey::ArrowRight).await?;
            record!("next-day", false);
            key(&ui, NamedKey::Enter).await?;
            record!("select", true);
            key(&ui, NamedKey::Enter).await?;
            record!("clear", false);
            focus(&ui, "month-0.day-2025-10-24").await?;
            key(&ui, NamedKey::ArrowRight).await?;
            record!("skip-weekend", false);
            key(&ui, NamedKey::PageDown).await?;
            record!("next-month-key", true);
            click(&ui, "previous").await?;
            record!("previous-button", false);
            click(&ui, "next").await?;
            record!("next-button", false);
            // February and March start on the same weekday in 2026. The 10th
            // keeps its physical slot, so a key must still transfer logical focus.
            ui.invoke_command("calendar.start-focus-test").await?;
            focus(&ui, "month-0.day-2026-02-10").await?;
            key(&ui, NamedKey::PageDown).await?;
            ui.wait_for_id("month-0.day-2026-03-10")
                .focused(true)
                .await?;
            key(&ui, NamedKey::Enter).await?;
            anyhow::ensure!(
                ui.find_by_id("month-0.cell-2026-03-10")
                    .await?
                    .snapshot()
                    .await?
                    .selected
                    == Some(true)
            );
            ui.invoke_command("calendar.jump-focus-test").await?;
            ui.wait_for_id("month-0.day-2026-04-10").visible().await?;
            let snapshot = ui.semantics_snapshot().await?;
            anyhow::ensure!(snapshot.nodes.iter().all(|node| !node.focused));
        }
        "range" => {
            click(&ui, "month-0.day-2025-10-12").await?;
            record!("restart", false);
            click(&ui, "month-0.day-2025-10-16").await?;
            record!("exclude", false);
            click(&ui, "month-0.day-2025-10-19").await?;
            record!("complete", true);
            let point = ui
                .find_by_id("month-0.day-2025-10-20")
                .await?
                .snapshot()
                .await?
                .bounds
                .center()
                .unwrap();
            ui.move_mouse(point).await?;
            record!("hover", false);
        }
        "rtl" => {
            focus(&ui, "month-1.day-2026-01-13").await?;
            key(&ui, NamedKey::ArrowLeft).await?;
            record!("rtl-arrow", false);
            key(&ui, NamedKey::Enter).await?;
            record!("max-resets", true);
            key(&ui, NamedKey::Enter).await?;
            record!("min-holds", false);
            key(&ui, NamedKey::Home).await?;
            record!("week-start", false);
        }
        "dropdown" => {
            assert_after_caption_order(&ui, false).await?;
            let years = choose(&ui, "month-0.year-dropdown", "2026").await?;
            record!("year", true);
            phases.last_mut().unwrap()["optionsBefore"] = years;
            let months = choose(&ui, "month-0.month-dropdown", "Jan").await?;
            record!("month", false);
            phases.last_mut().unwrap()["optionsBefore"] = months;
            click(&ui, "next").await?;
            record!("limit", true);
        }
        "dropdown-wide" | "dropdown-rtl" => assert_after_caption_order(&ui, true).await?,
        "motion-focus" => {
            focus(&ui, "month-0.day-2025-10-15").await?;
            key(&ui, NamedKey::PageDown).await?;
            ui.wait_for_id("month-0.day-2025-11-15")
                .focused(true)
                .await?;
            ui.invoke_command("calendar.motion-inactive").await?;
            record!("focused-navigation", false);
        }
        "motion-ltr" | "motion-rtl" | "motion-reduced" => {
            ui.invoke_command("calendar.motion-midpoint").await?;
            ui.wait_for_id("month-0.day-2025-11-12").visible().await?;
            record!("motion-midpoint", true);
            let sample = ui.semantics_snapshot().await?;
            anyhow::ensure!(
                sample
                    .unique_node_by_automation_id("month-0.day-2025-10-15")
                    .is_none()
            );
            if case.kind == "motion-reduced" {
                ui.invoke_command("calendar.motion-inactive").await?;
            } else {
                ui.invoke_command("calendar.motion-end").await?;
            }
            record!("motion-settled", true);
            let settled = ui.semantics_snapshot().await?;
            let id = "month-0.day-2025-11-12";
            let at_mid = sample.unique_node_by_automation_id(id).unwrap().bounds.x;
            let at_end = settled.unique_node_by_automation_id(id).unwrap().bounds.x;
            let grid = settled
                .unique_node_by_automation_id("month-0.grid")
                .unwrap()
                .bounds;
            let fraction = match case.kind.as_str() {
                "motion-reduced" => 0.0,
                "motion-rtl" => -0.224_439,
                _ => 0.224_439,
            };
            anyhow::ensure!((at_mid - at_end - fraction * grid.width).abs() < 0.1);
        }
        "static" => {
            click(&ui, "next").await?;
            record!("next", true);
        }
        _ => anyhow::bail!("Unknown Calendar case {}", case.kind),
    }
    std::fs::write(
        format!("artifacts/native-calendar-{}.json", case.key()),
        serde_json::to_vec(&phases)?,
    )?;
    println!("{} native Calendar states for {}", phases.len(), case.key());
    Ok(())
}
