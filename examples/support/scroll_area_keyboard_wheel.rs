//! Windows keyboard and default wheel interaction in the shared focus scene.
use super::*;
use gfx_ui_shadcn::scroll_area::ScrollAreaContext;
use std::time::Instant;

const CASES: &str = include_str!("../../tests/fixtures/scroll-area-keyboard-wheel-cases.json");
const ROUTING: &str = include_str!("../../tests/fixtures/scroll-area-wheel-routing.json");

pub(super) fn fixture(case: &Value) -> &str {
    case["fixture"].as_str().unwrap_or("covers-viewport")
}

pub(super) fn selected_case() -> anyhow::Result<Option<Value>> {
    let Ok(id) = std::env::var("SHADCN_SCROLL_KEYBOARD_WHEEL") else {
        return Ok(None);
    };
    serde_json::from_str::<Vec<Value>>(CASES)?
        .into_iter()
        .chain(serde_json::from_str::<Vec<Value>>(ROUTING)?)
        .find(|case| case["id"] == id)
        .map(Some)
        .ok_or_else(|| anyhow::anyhow!("Unknown keyboard and wheel case: {id}"))
}

pub(super) fn observe_activity(
    setup: &mut Rect,
    outer: ScrollAreaContext,
    inner: Option<ScrollAreaContext>,
) -> Vec<WatchHandle> {
    let count = 1 + usize::from(inner.is_some());
    let current = StateCell::new([[false; 2]; 2]);
    let value = gfx_ui::var::State::new(json!(current.get_val()[..count]).to_string());
    setup.semantic_value(&value);
    std::iter::once(outer)
        .chain(inner)
        .enumerate()
        .map(|(index, scroll)| {
            let current = current.clone();
            let value = value.clone();
            scroll.watch_activity(move |activity| {
                let mut state = current.get_val();
                state[index] = [activity.scrolling_x, activity.scrolling_y];
                value.set(json!(state[..count]).to_string());
                current.set(state);
            })
        })
        .collect()
}

pub(super) async fn capture(
    ui: UiAutomation,
    style: &str,
    mode: &str,
    case: &Value,
    rtl: bool,
) -> anyhow::Result<()> {
    let id = case["id"].as_str().unwrap();
    let focus = case["focus"].as_str().unwrap_or("outer");
    let key = match case["key"].as_str() {
        Some("ArrowRight") => NamedKey::ArrowRight,
        None => NamedKey::ArrowDown,
        Some(value) => anyhow::bail!("Unknown keyboard and wheel key: {value}"),
    };
    let [mouse_x, mouse_y] = dimensions(&case["point"]);
    let [wheel_x, wheel_y]: [f32; 2] = dimensions(&case["wheel"]);
    let delay = case["delay"].as_u64().unwrap_or(55);
    let offsets = |snapshot: &AutomationSnapshot| -> anyhow::Result<Vec<[f32; 2]>> {
        let read = |view, body| -> anyhow::Result<[f32; 2]> {
            Ok(offset(
                node(snapshot, view)?.bounds,
                node(snapshot, body)?.bounds,
                rtl,
            ))
        };
        let mut values = vec![read("outer", "outer-body")?];
        if !case["inner"].is_null() {
            values.push(read("inner", "inner-body")?);
        }
        Ok(values)
    };

    ui.wait_for_id("setup").visible().await?;
    ui.find_by_id("setup").await?.click().await?;
    ui.find_by_id(focus)
        .await?
        .focus_with_visibility(false)
        .await?;
    ui.move_mouse((mouse_x, mouse_y)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let initial = offsets(&ui.semantics_snapshot().await?)?;
    if let Some(settled) = case.get("settled") {
        let expected_start: Vec<[f32; 2]> = ["outer", "inner"]
            .into_iter()
            .filter_map(|key| case.get(key).map(dimensions))
            .collect();
        anyhow::ensure!(initial == expected_start, "{id} started at {initial:?}");
        if case["shift"] == true {
            ui.set_modifiers(gfx_ui::input::ModifiersState::SHIFT)
                .await?;
        }
        ui.scroll(-wheel_x / 40., -wheel_y / 40.).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let actual = offsets(&snapshot)?;
        let expected = serde_json::from_value::<Vec<[f32; 2]>>(settled.clone())?;
        anyhow::ensure!(node(&snapshot, focus)?.focused, "{id} lost focus");
        anyhow::ensure!(
            actual == expected,
            "{id} reached {actual:?}, expected {expected:?}"
        );
        println!("{id} reached {actual:?}");
        return Ok(());
    }
    let mut samples = vec![(0, initial.clone())];
    let mut wheel = None;
    let start = Instant::now();
    ui.press_key(Key::Named(key)).await?;

    while start.elapsed() < Duration::from_millis(370) {
        let point = offsets(&ui.semantics_snapshot().await?)?;
        let elapsed = start.elapsed().as_millis();
        if samples.last().unwrap().1 != point {
            samples.push((elapsed, point.clone()));
        }
        if elapsed >= u128::from(delay) && wheel.is_none() {
            // Automation accepts native wheel units. Scroll Area maps a detent to 40 logical px.
            ui.scroll(-wheel_x / 40., -wheel_y / 40.).await?;
            wheel = Some((elapsed, point));
        }
    }

    let snapshot = ui.semantics_snapshot().await?;
    let settled = offsets(&snapshot)?;
    let Some(AutomationValue::Text(activity)) = &node(&snapshot, "setup")?.value else {
        anyhow::bail!("The activity observer did not publish a value");
    };
    let activity: Value = serde_json::from_str(activity)?;
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-keyboard-wheel-{id}");
    let frame = format!("{prefix}.png");
    ui.screenshot_full().await?.save(&frame)?;
    let (time, position) = wheel.ok_or_else(|| anyhow::anyhow!("Wheel input was not delivered"))?;
    let report = json!({
        "operation": id,
        "initial": initial,
        "settled": settled,
        "samples": samples,
        "activity": activity,
        "wheel": {"time": time, "offsets": position},
        "focusHeld": node(&snapshot, focus)?.focused,
        "frame": frame,
    });
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    Ok(())
}
