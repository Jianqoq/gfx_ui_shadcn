//! Verifies that a mounted viewport keeps focus and offsets when the backing scale changes.
use super::{SCALES, apply_backing_scale, position, record, value};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
};
use serde_json::json;

pub(super) async fn capture(
    ui: &UiAutomation,
    style: &str,
    mode: &str,
    axis: &str,
) -> anyhow::Result<()> {
    let scene = format!("dpi-transitions-{axis}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    let horizontal = axis == "horizontal";
    let navigation = if horizontal {
        NamedKey::ArrowRight
    } else {
        NamedKey::ArrowDown
    };
    let offset = usize::from(!horizontal);
    let viewport = ui.find_by_id("viewport").await?;
    let reset = ui.find_by_id("reset").await?;
    let thumb = ui.wait_for_id("extra-thumb").visible().await?;
    let mut phases = Vec::new();
    let mut expected_drag = None;
    for (step, scale) in SCALES.into_iter().chain([SCALES[0]]).enumerate() {
        reset.click().await?;
        viewport.focus_with_visibility(true).await?;
        ui.press_key(Key::Named(navigation)).await?;
        ui.wait_for_id("status")
            .value(if horizontal { "[40,0]" } else { "[0,40]" })
            .await?;
        let before = value(ui, horizontal).await?;
        anyhow::ensure!(
            before["offset"][offset].as_f64() == Some(40.),
            "Keyboard scroll did not seed the expected offset"
        );
        apply_backing_scale(ui, scale).await?;
        let mut retained = record(
            ui,
            horizontal,
            &prefix,
            &format!("{step}-retained"),
            Some(scale),
            None,
        )
        .await?;
        anyhow::ensure!(
            viewport.snapshot().await?.focused,
            "Scale {scale}% lost viewport focus"
        );
        let state = &retained["state"];
        anyhow::ensure!(
            state["offset"] == before["offset"],
            "Scale {scale}% changed the scroll offset"
        );
        for key in ["lengths", "starts"] {
            for bar in 0..2 {
                let difference =
                    (state[key][bar].as_f64().unwrap() - before[key][bar].as_f64().unwrap()).abs();
                anyhow::ensure!(
                    difference <= 0.025,
                    "Scale {scale}% changed {key} for scrollbar {bar}"
                );
            }
        }
        retained["before"] = before;
        retained["focused"] = json!(true);
        phases.push(retained);

        let point = position(thumb.snapshot().await?.bounds, horizontal, 0.5);
        ui.move_mouse(point).await?;
        ui.mouse_down(MouseButton::Left).await?;
        let moved = if horizontal {
            (point.0 + 18., point.1)
        } else {
            (point.0, point.1 + 18.)
        };
        ui.move_mouse(moved).await?;
        ui.mouse_up(MouseButton::Left).await?;
        let dragged = record(
            ui,
            horizontal,
            &prefix,
            &format!("{step}-dragged"),
            Some(scale),
            None,
        )
        .await?;
        let actual = dragged["state"]["offset"][offset].as_f64().unwrap();
        anyhow::ensure!(
            actual > 40. && actual == *expected_drag.get_or_insert(actual),
            "Extra thumb drag at {scale}% ended at {actual}"
        );
        phases.push(dragged);
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({ "style": style, "mode": mode, "scene": scene, "phases": phases }),
        )?,
    )?;
    Ok(())
}
