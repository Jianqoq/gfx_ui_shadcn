//! Measure the same installed Card fixtures at explicit GPU capture scales.
use super::{HEIGHT, Scene, WIDTH, fixture, frames, metrics};
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        app::Window,
        automation::UiAutomation,
        build::{BuildContext, Widget},
        rendering::capture::CaptureSize,
    },
    style::Style,
};
use std::time::Duration;

const COMMAND: &str = "card.capture-raster";
const STATUS: &str = "card-raster-capture";
pub struct Capture;

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_CARD_SCALES").is_some()
}

pub fn register(scene: &mut Scene, ctx: &mut BuildContext) -> anyhow::Result<()> {
    scene
        .root
        .automation_id(STATUS)
        .semantic_checked(&scene.raster_saved);
    ctx.register_command(
        scene.id(),
        &Command::new(COMMAND, "Capture Card at device scales", |event| {
            event.sender().send(Capture)?;
            Ok(())
        }),
    )?;
    Ok(())
}

pub async fn drive(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.invoke_command(COMMAND).await?;
    ui.wait_for_id(STATUS)
        .checked(true)
        .timeout(Duration::from_secs(25))
        .await?;
    Ok(())
}

pub fn save(window: &mut Window<Scene>, style: Style) -> anyhow::Result<()> {
    let name = if style == Style::Vega { "vega" } else { "nova" };
    for (dpi, scale) in [(100, 1.), (125, 1.25), (150, 1.5), (200, 2.)] {
        for group in ["composition", "media", "raster"] {
            let mut boxes = Vec::new();
            let image = window.capture_widget(CaptureSize::new(WIDTH, HEIGHT, scale)?, |ctx| {
                let mut scene = Scene::build(ctx)?;
                fixture::populate(&mut scene.root, style, group)?;
                let snapshot = frames::idle(scene.as_mut(), ctx, (WIDTH as f32, HEIGHT as f32))?;
                boxes = metrics(&snapshot);
                Ok(scene)
            })?;
            let stem = format!("artifacts/native-card-scale-{name}-{group}-{dpi}");
            image.save(format!("{stem}.png"))?;
            std::fs::write(
                format!("{stem}.json"),
                serde_json::to_string_pretty(&boxes)?,
            )?;
        }
    }
    window.get_widget_mut().unwrap().raster_saved.set(true);
    Ok(())
}
