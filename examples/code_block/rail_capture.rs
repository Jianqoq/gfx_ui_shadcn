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
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.mouse_down_at(track, MouseButton::Left).await?;
    let shifted = async {
        let jump = offset(ui, axis).await?;
        anyhow::ensure!(
            jump > track_maximum / 2.0,
            "Shift click did not immediately jump to the pointer: {jump}"
        );
        let thumb_id = if vertical {
            "code-thumb-y"
        } else {
            "code-thumb-x"
        };
        let thumb = ui.find_by_id(thumb_id).await?.snapshot().await?.bounds;
        let center = thumb.center().unwrap();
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
        let next = if vertical {
            (track.0, track.1 + 8.0)
        } else {
            (track.0 + 8.0, track.1)
        };
        ui.move_mouse(next).await?;
        let dragged = reach(ui, axis, jump + 5.0).await?;
        anyhow::ensure!(
            dragged < track_maximum,
            "Shift drag jumped to the range endpoint"
        );
        Ok::<_, anyhow::Error>((jump, dragged))
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    let (shift_jump, shift_dragged) = shifted?;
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
    let receipt = json!({"first": first, "repeated": repeated, "paused": paused,
        "resumed": resumed, "released": released, "settled": settled, "clickSettled": click_settled,
        "clickInFlight": click_in_flight, "trackSettled": track_settled, "trackPage": track_page,
        "trackMaximum": track_maximum, "shiftJump": shift_jump, "shiftDragged": shift_dragged,
        "shiftButton": shift_button});
    std::fs::write(
        format!("artifacts/native-code-block-rail-{}.json", case.key()),
        serde_json::to_vec(&receipt)?,
    )?;
    println!("Thin scrollbar button hold for {}: {receipt}", case.key());
    Ok(())
}
