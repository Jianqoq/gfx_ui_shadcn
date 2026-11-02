//! Real native wheel routing and first-entry arrow hover against the official browser fixture.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    lib::tokio::time::sleep,
    semantics::AutomationSnapshot,
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

fn reading(snapshot: &AutomationSnapshot) -> anyhow::Result<Value> {
    let popup = snapshot
        .unique_node_by_automation_id("light-scroll-content")
        .context("missing native scroll popup")?
        .bounds;
    let group = snapshot
        .unique_node_by_automation_id("light-scroll-group")
        .context("missing native scroll group")?
        .bounds;
    Ok(
        json!({"scroll":popup.y-group.y,"height":popup.height,"popupY":popup.y,
        "groupHeight":group.height,"x":popup.x,"width":popup.width,"focused":snapshot.nodes.iter().find(|n|n.focused).and_then(|n|n.automation_id.clone())}),
    )
}
pub(super) fn matches(native: &Value, source: &Value) -> bool {
    ["scroll", "height", "popupY", "groupHeight", "x", "width"]
        .iter()
        .all(|key| (native[key].as_f64().unwrap() - source[key].as_f64().unwrap()).abs() < 0.05)
}
async fn open(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.find_by_id("light-scroll-trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("light-scroll-content").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    reading(&ui.semantics_snapshot().await?)
}
pub(super) async fn hover_to(
    ui: &UiAutomation,
    initial: &Value,
    expected: &Value,
    up: bool,
) -> anyhow::Result<Value> {
    let target = expected.as_array().unwrap().last().unwrap();
    let started = Instant::now();
    let y = initial["popupY"].as_f64().unwrap() as f32
        + if up {
            12.
        } else {
            initial["height"].as_f64().unwrap() as f32 - 12.
        };
    ui.move_mouse((
        initial["x"].as_f64().unwrap() as f32 + initial["width"].as_f64().unwrap() as f32 / 2.,
        y,
    ))
    .await?;
    let mut moved = false;
    loop {
        let sample = reading(&ui.semantics_snapshot().await?)?;
        if (sample["scroll"].as_f64().unwrap() - initial["scroll"].as_f64().unwrap()).abs() > 0.05 {
            moved = true;
            assert!(
                expected
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| matches(&sample, s)),
                "native arrow step is outside the actual source trajectory: {sample}"
            );
        }
        if matches(&sample, target) {
            break;
        }
        anyhow::ensure!(
            started.elapsed() < Duration::from_millis(if moved { 3000 } else { 750 }),
            "first entry/continuous hover failed up={up}: {sample}, target {target}"
        );
        sleep(Duration::from_millis(2)).await;
    }
    ui.move_mouse((1000., 350.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let stopped = reading(&ui.semantics_snapshot().await?)?;
    assert!(
        matches(&stopped, target),
        "leaving changed the last source-matched step: {stopped}"
    );
    sleep(Duration::from_millis(160)).await;
    assert!(
        matches(&reading(&ui.semantics_snapshot().await?)?, &stopped),
        "leaving the arrow must stop scrolling"
    );
    Ok(stopped)
}

pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-scroll")
        .step("official arrow and wheel behavior", move |ui| {
            run(ui, style)
        })
}

async fn run(ui: UiAutomation, style: &'static str) -> anyhow::Result<()> {
    let aligned = std::env::var("SHADCN_SELECT_ALIGN").as_deref() != Ok("false");
    let selection = std::env::var("SHADCN_SELECT_VALUE")?
        .trim_start_matches("option-")
        .parse::<usize>()?;
    let oracle: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-scroll-browser.json"
    ))?;
    let spec = oracle
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            row["style"] == style && row["aligned"] == aligned && row["selection"] == selection
        })
        .context("missing official scroll scenario")?;
    ui.resize_logical(1040, 360).await?;
    ui.move_mouse((1000., 350.)).await?;
    let initial = open(&ui).await?;
    assert!(
        matches(&initial, &spec["initial"]),
        "initial {style} aligned={aligned} selection={selection}: {initial}"
    );
    let hover = if aligned {
        let down = hover_to(&ui, &initial, &spec["steps"], false).await?;
        let up = hover_to(&ui, &down, &spec["upSteps"], true).await?;
        json!({"down": down, "up": up})
    } else {
        Value::Null
    };

    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id("light-scroll-trigger")
        .expanded(false)
        .await?;
    open(&ui).await?;
    let mut wheels = Vec::new();
    for (index, delta) in [2500., 2500., -2500., 0.125].into_iter().enumerate() {
        let p = reading(&ui.semantics_snapshot().await?)?;
        ui.move_mouse((
            p["x"].as_f64().unwrap() as f32 + p["width"].as_f64().unwrap() as f32 / 2.,
            p["popupY"].as_f64().unwrap() as f32 + p["height"].as_f64().unwrap() as f32 / 2.,
        ))
        .await?;
        ui.scroll(0., -delta).await?;
        ui.move_mouse((1000., 350.)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let result = reading(&ui.semantics_snapshot().await?)?;
        assert!(
            matches(&result, &spec["wheels"][index]),
            "wheel {index} {style} aligned={aligned} selection={selection}: {result}, expected {}",
            spec["wheels"][index]
        );
        wheels.push(result);
    }
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id("light-scroll-trigger")
        .expanded(false)
        .await?;
    let reopened = open(&ui).await?;
    assert!(
        matches(&reopened, &spec["reopened"]),
        "reopened: {reopened}"
    );
    let mut navigation = Vec::new();
    for (index, key) in [NamedKey::End, NamedKey::Home].into_iter().enumerate() {
        ui.press_key(Key::Named(key)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let result = reading(&ui.semantics_snapshot().await?)?;
        assert!(
            matches(&result, &spec["navigation"][index]),
            "keyboard {key:?}: {result}, expected {}",
            spec["navigation"][index]
        );
        navigation.push(result);
    }
    let stem = format!("artifacts/native-select-scroll-{style}-{aligned}-{selection}");
    std::fs::write(
        format!("{stem}.json"),
        serde_json::to_string_pretty(&json!({
            "style": style, "aligned": aligned, "selection": selection,
            "initial": initial, "hover": hover, "wheels": wheels,
            "reopened": reopened, "navigation": navigation, "all_assertions_completed": true
        }))?,
    )?;
    ui.screenshot_full().await?.save(format!("{stem}.png"))?;
    Ok(())
}
