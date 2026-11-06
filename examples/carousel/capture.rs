use super::{Case, scene::READING};
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationBounds,
};
use serde_json::{Value, json};
use std::time::Duration;

fn geometry(bounds: AutomationBounds) -> Value {
    json!({"x":bounds.x, "y":bounds.y, "width":bounds.width, "height":bounds.height})
}
async fn click(ui: &UiAutomation, part: &str) -> anyhow::Result<()> {
    let point = ui
        .find_by_id(format!("carousel-{part}"))
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .unwrap();
    ui.mouse_down_at(point, MouseButton::Left).await?;
    ui.mouse_up_at(point, MouseButton::Left).await?;
    Ok(())
}

async fn record(
    ui: &UiAutomation,
    phases: &mut Vec<Value>,
    case: &Case,
    phase: &str,
    screenshot: bool,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(6)).await?;
    ui.invoke_command("carousel.read").await?;
    let mut state = READING
        .lock()
        .unwrap()
        .take()
        .expect("native carousel reading");
    anyhow::ensure!(state["moving"] == false, "Carousel still moving at {phase}");
    let snapshot = ui.semantics_snapshot().await?;
    let viewport = snapshot
        .unique_node_by_automation_id("carousel-viewport")
        .unwrap();
    state["viewport"] = geometry(viewport.bounds);
    state["controls"] = json!(["previous", "next"].map(|part| {
        let id = format!("carousel-{part}");
        let node = snapshot.unique_node_by_automation_id(&id).unwrap();
        json!({"part":part, "box":geometry(node.bounds), "disabled":node.disabled, "focused":node.focused})
    }));
    state["slideBoxes"] = Value::Array(
        (0..if case.kind == "one" { 1 } else { 5 })
            .map(|i| {
                let id = format!("slide-{i}");
                let node = snapshot.unique_node_by_automation_id(&id).unwrap();
                geometry(node.bounds)
            })
            .collect(),
    );
    phases.push(json!({"phase":phase, "state":state}));
    if screenshot {
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-carousel-{}-{phase}.png",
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
    ui.wait_for_id("slide-0").visible().await?;
    record!("initial", true);
    match case.kind.as_str() {
        "one" => {
            ui.invoke_command("carousel.advance").await?;
            record!("boundary", false);
        }
        "rtl-loop" => {
            click(&ui, "previous").await?;
            record!("wrapped", true);
            click(&ui, "next").await?;
            record!("wrap-back", false);
        }
        "horizontal" | "grouped" | "vertical" => {
            click(&ui, "next").await?;
            record!("next", true);
            ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            record!("arrow", false);
            click(&ui, "previous").await?;
            record!("previous", false);
            if case.kind == "horizontal" {
                ui.mouse_down_at((358., 150.), MouseButton::Left).await?;
                for step in 1..=10 {
                    ui.move_mouse((358. - 23.2 * step as f32, 150.)).await?;
                }
                std::thread::sleep(Duration::from_millis(210));
                ui.mouse_up_at((126., 150.), MouseButton::Left).await?;
                record!("drag", true);
            }
            if case.kind == "grouped" {
                ui.invoke_command("carousel.resize").await?;
                record!("resize", true);
            }
        }
        _ => anyhow::bail!("Unknown Carousel case {}", case.kind),
    }
    std::fs::write(
        format!("artifacts/native-carousel-{}.json", case.key()),
        serde_json::to_vec(&phases)?,
    )?;
    println!("{} native Carousel states for {}", phases.len(), case.key());
    Ok(())
}
