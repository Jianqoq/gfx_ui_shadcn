use super::{Case, scene::READING};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{ModifiersState, MouseButton},
    lib::tokio::time::sleep,
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

async fn reading(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("code.read").await?;
    Ok(READING.lock().unwrap().take().unwrap())
}

async fn offset(ui: &UiAutomation, axis: usize) -> anyhow::Result<f64> {
    Ok(reading(ui).await?["scroll"][axis].as_f64().unwrap())
}

async fn reach(ui: &UiAutomation, axis: usize, target: f64) -> anyhow::Result<f64> {
    let end = Instant::now() + Duration::from_secs(2);
    loop {
        let offset = offset(ui, axis).await?;
        if offset >= target {
            return Ok(offset);
        }
        anyhow::ensure!(
            Instant::now() < end,
            "Held scrollbar stopped at {offset}, expected at least {target}"
        );
        sleep(Duration::from_millis(12)).await;
    }
}

fn shift_pointer((x, y): (f32, f32), vertical: bool, along: f32, across: f32) -> (f32, f32) {
    if vertical {
        (x - across, y + along)
    } else {
        (x + along, y + across)
    }
}

async fn thumb_center(ui: &UiAutomation, vertical: bool) -> anyhow::Result<(f32, f32)> {
    let id = if vertical {
        "code-thumb-y"
    } else {
        "code-thumb-x"
    };
    Ok(ui
        .find_by_id(id)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .unwrap())
}

async fn expect_offset(
    ui: &UiAutomation,
    axis: usize,
    expected: f64,
    step: &str,
) -> anyhow::Result<f64> {
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let actual = offset(ui, axis).await?;
    anyhow::ensure!(
        (actual - expected).abs() <= 0.01,
        "{step}: {actual}, expected {expected}"
    );
    Ok(actual)
}

async fn thumb_snap(ui: &UiAutomation, vertical: bool) -> anyhow::Result<Value> {
    let axis = usize::from(vertical);
    let center = thumb_center(ui, vertical).await?;
    let origin = offset(ui, axis).await?;
    let motion = if vertical { 45.0 } else { 90.0 };
    let position = shift_pointer(center, vertical, motion, 0.0);
    let gutter = shift_pointer(center, vertical, motion, 80.0);
    let away = shift_pointer(center, vertical, motion, 88.0);
    ui.mouse_down_at(center, MouseButton::Left).await?;
    let dragged = async {
        ui.move_mouse(position).await?;
        let moved = reach(ui, axis, origin + 10.0).await?;
        ui.move_mouse(gutter).await?;
        let near = expect_offset(ui, axis, moved, "drag inside gutter").await?;
        ui.move_mouse(away).await?;
        let snapped = expect_offset(ui, axis, origin, "drag outside gutter").await?;
        ui.move_mouse(position).await?;
        let returned = expect_offset(ui, axis, moved, "drag returning to rail").await?;
        ui.move_mouse(away).await?;
        expect_offset(ui, axis, origin, "drag leaving before release").await?;
        Ok::<_, anyhow::Error>((moved, near, snapped, returned))
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    let (moved, near, snapped, returned) = dragged?;
    ui.move_mouse(position).await?;
    let released =
        expect_offset(ui, axis, origin, "pointer moved after release outside rail").await?;
    Ok(
        json!({ "origin": origin, "moved": moved, "near": near, "snapped": snapped,
        "returned": returned, "released": released }),
    )
}

async fn rapid_step(
    ui: &UiAutomation,
    axis: usize,
    forward: (f32, f32),
    second: (f32, f32),
    reverse: bool,
) -> anyhow::Result<Value> {
    ui.invoke_command("code.origin").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.mouse_down_at(forward, MouseButton::Left).await?;
    let initial = reach(ui, axis, 2.0).await;
    ui.mouse_up(MouseButton::Left).await?;
    initial?;
    ui.move_mouse(second).await?;
    let approach = reach(ui, axis, 10.0).await?;
    ui.mouse_down_at(second, MouseButton::Left).await?;
    ui.mouse_up(MouseButton::Left).await?;

    let end = Instant::now() + Duration::from_secs(2);
    let mut peak = approach;
    let mut returned = false;
    loop {
        let current = offset(ui, axis).await?;
        peak = peak.max(current);
        returned |= current < peak - 1.0;
        let settled = if reverse {
            current <= 0.01
        } else {
            current >= 79.99
        };
        if settled {
            anyhow::ensure!(
                !reverse || returned && peak > approach + 1.0,
                "Reverse press lost forward motion: {peak} from {approach}"
            );
            let settled = expect_offset(
                ui,
                axis,
                if reverse { 0.0 } else { 80.0 },
                "rapid press settled",
            )
            .await?;
            return Ok(
                json!({ "approach": approach, "peak": peak, "returned": returned, "settled": settled }),
            );
        }
        anyhow::ensure!(
            Instant::now() < end,
            "Rapid press failed to settle at offset {current}"
        );
    }
}

pub(super) async fn run(ui: &UiAutomation, case: &Case) -> anyhow::Result<()> {
    let vertical = case.kind == "vertical";
    let axis = usize::from(vertical);
    let id = if vertical {
        "code-rail-y"
    } else {
        "code-rail-x"
    };
    ui.wait_for_id(id).visible().await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let rail = ui.find_by_id(id).await?.snapshot().await?.bounds;
    let viewport = ui
        .find_by_id("code-viewport")
        .await?
        .snapshot()
        .await?
        .bounds;
    let outside = viewport.center().unwrap();
    let button = (rail.x + rail.width - 5.0, rail.y + rail.height - 5.0);
    ui.mouse_down_at(button, MouseButton::Left).await?;
    let held = async {
        let first = reach(ui, axis, 39.0).await?;
        anyhow::ensure!(
            first <= 40.0,
            "Button's initial step exceeded 40 px: {first}"
        );
        let repeated = reach(ui, axis, 100.0).await?;
        ui.move_mouse(outside).await?;
        sleep(Duration::from_millis(130)).await;
        let paused = offset(ui, axis).await?;
        sleep(Duration::from_millis(140)).await;
        anyhow::ensure!(
            offset(ui, axis).await? == paused,
            "Pointer leaving the button did not pause the hold"
        );
        ui.move_mouse(button).await?;
        let resumed = reach(ui, axis, paused + 60.0).await?;
        Ok::<_, anyhow::Error>((first, repeated, paused, resumed))
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    let (first, repeated, paused, resumed) = held?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let released = offset(ui, axis).await?;
    sleep(Duration::from_millis(150)).await;
    let settled = offset(ui, axis).await?;
    anyhow::ensure!(released == settled, "Scrollbar still moved after release");

    ui.invoke_command("code.origin").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.click(button, MouseButton::Left).await?;
    let click_in_flight = reach(ui, axis, 2.0).await?;
    anyhow::ensure!(
        click_in_flight < 39.0,
        "Short click had no observable intermediate offset: {click_in_flight}"
    );
    sleep(Duration::from_millis(350)).await;
    let click_settled = offset(ui, axis).await?;
    anyhow::ensure!(click_settled == 40.0, "A released click kept repeating");

    ui.invoke_command("code.origin").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let track = if vertical {
        (button.0, rail.y + rail.height * 0.75)
    } else {
        (rail.x + rail.width * 0.75, button.1)
    };
    let state = reading(ui).await?;
    let track_page = state["viewport"][axis].as_f64().unwrap() * 0.875;
    let track_maximum = state["maximum"][axis].as_f64().unwrap();
    ui.mouse_down_at(track, MouseButton::Left).await?;
    let track_held = async {
        reach(ui, axis, track_page + 10.0).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let stop = offset(ui, axis).await?;
        anyhow::ensure!(stop < track_maximum, "Track hold overscrolled its thumb");
        let thumb_id = if vertical {
            "code-thumb-y"
        } else {
            "code-thumb-x"
        };
        let thumb = ui.find_by_id(thumb_id).await?.snapshot().await?.bounds;
        let delta = if vertical {
            thumb.y + thumb.height - track.1
        } else {
            thumb.x + thumb.width - track.0
        };
        anyhow::ensure!(
            delta.abs() <= 1.0,
            "Track stopped with a {delta}px gap to the thumb edge"
        );
        Ok::<_, anyhow::Error>(stop)
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    let track_settled = track_held?;
    sleep(Duration::from_millis(160)).await;
    anyhow::ensure!(
        offset(ui, axis).await? == track_settled,
        "Track hold moved after release"
    );
    ui.invoke_command("code.origin").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let thumb_snap = thumb_snap(ui, vertical).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let pre_jump = offset(ui, axis).await?;
    ui.mouse_down_at(track, MouseButton::Left).await?;
    let shifted = async {
        let jump = offset(ui, axis).await?;
        anyhow::ensure!(
            jump > track_maximum / 2.0,
            "Shift click did not immediately jump to the pointer: {jump}"
        );
        let center = thumb_center(ui, vertical).await?;
        let delta = if vertical {
            center.1 - track.1
        } else {
            center.0 - track.0
        };
        anyhow::ensure!(
            delta.abs() <= 1.0,
            "Shift click placed the thumb {delta}px off center"
        );
        ui.set_modifiers(ModifiersState::empty()).await?;
        sleep(Duration::from_millis(310)).await;
        anyhow::ensure!(
            offset(ui, axis).await? == jump,
            "Shift click started auto-repeat"
        );
        let next = shift_pointer(track, vertical, 8.0, 0.0);
        ui.move_mouse(next).await?;
        let dragged = reach(ui, axis, jump + 5.0).await?;
        anyhow::ensure!(
            dragged < track_maximum,
            "Shift drag jumped to the range endpoint"
        );
        ui.move_mouse(shift_pointer(next, vertical, 0.0, 100.0))
            .await?;
        let snapped = expect_offset(ui, axis, pre_jump, "Shift drag outside gutter").await?;
        ui.move_mouse(next).await?;
        let returned = expect_offset(ui, axis, dragged, "Shift drag returning to rail").await?;
        Ok::<_, anyhow::Error>((jump, dragged, snapped, returned))
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    let (shift_jump, shift_dragged, shift_snapped, shift_returned) = shifted?;
    sleep(Duration::from_millis(180)).await;
    anyhow::ensure!(
        offset(ui, axis).await? == shift_dragged,
        "Shift drag moved after release"
    );
    ui.invoke_command("code.origin").await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.mouse_down_at(button, MouseButton::Left).await?;
    let shifted_button = async {
        reach(ui, axis, 39.0).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        sleep(Duration::from_millis(310)).await;
        let step = offset(ui, axis).await?;
        anyhow::ensure!(
            step == 40.0,
            "Shift held on a button should produce one step"
        );
        Ok::<_, anyhow::Error>(step)
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    let shift_button = shifted_button?;
    let before = if vertical {
        (button.0, rail.y + 5.0)
    } else {
        (rail.x + 5.0, button.1)
    };
    let rapid_forward = rapid_step(ui, axis, button, button, false).await?;
    let rapid_reverse = rapid_step(ui, axis, button, before, true).await?;
    let receipt = json!({"first": first, "repeated": repeated, "paused": paused,
        "resumed": resumed, "released": released, "settled": settled, "clickSettled": click_settled,
        "clickInFlight": click_in_flight, "trackSettled": track_settled, "trackPage": track_page,
        "trackMaximum": track_maximum, "shiftJump": shift_jump, "shiftDragged": shift_dragged,
        "shiftButton": shift_button, "thumbSnap": thumb_snap, "shiftOrigin": pre_jump,
        "shiftSnapped": shift_snapped, "shiftReturned": shift_returned,
        "rapid": { "forward": rapid_forward, "reverse": rapid_reverse }});
    std::fs::write(
        format!("artifacts/native-code-block-rail-{}.json", case.key()),
        serde_json::to_vec(&receipt)?,
    )?;
    println!("Thin scrollbar button hold for {}: {receipt}", case.key());
    Ok(())
}
