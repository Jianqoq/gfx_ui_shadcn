//! Actual native Empty acceptance; same authored trees as the official reference.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/empty_fixture.rs"]
mod fixture;
#[path = "../tests/support/frames.rs"]
mod frames;
#[path = "empties/svg_capture.rs"]
mod svg_capture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::DynChildren,
        macros::{app, component},
        rendering::capture::CaptureSize,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::time::Duration;
const WIDTH: u32 = 1040;
const HEIGHT: u32 = 1000;
const CAPTURE_SCALES: &str = "empty.capture-scales";

struct CaptureScales;

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
    #[default(StateCell::new(false))]
    captured: StateCell<bool>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        fixture::populate(&mut self.root, style())?;
        if std::env::var_os("SHADCN_EMPTY_SCALES").is_some() {
            self.root
                .automation_id("scale-capture")
                .semantic_checked(&self.captured);
            ctx.register_command(
                self.id(),
                &Command::new(CAPTURE_SCALES, "Capture Empty sizes", |event| {
                    event.sender().send(CaptureScales)?;
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}
fn style() -> Style {
    if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Empty parts".into(),
        width: WIDTH,
        height: HEIGHT,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let recipe = style();
        let style = if recipe == Style::Nova {
            "nova"
        } else {
            "vega"
        };
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-empty").step(
                "six independent Empty parts",
                move |ui| async move {
                    ui.wait_for_id("light-standalone-heading").visible().await?;
                    ui.move_mouse((1020.0, 980.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let mut parts = capture::metrics(&snapshot);
                    parts.retain(|row| row["id"] != "scale-capture");
                    std::fs::write(
                        format!("artifacts/native-empty-{style}.json"),
                        serde_json::to_string_pretty(&parts)?,
                    )?;
                    let image = ui.screenshot_full().await?;
                    let ink = svg_capture::verify(&image, &snapshot, recipe)?;
                    std::fs::write(
                        format!("artifacts/native-empty-svg-ink-{style}.json"),
                        serde_json::to_string_pretty(&ink)?,
                    )?;
                    image.save(format!("artifacts/native-empty-{style}.png"))?;
                    assert_eq!(
                        snapshot
                            .unique_node_by_automation_id("light-icon-title")
                            .unwrap()
                            .heading_level,
                        None
                    );
                    ui.find_by_id("light-icon-create").await?.click().await?;
                    assert!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-icon-create")
                            .unwrap()
                            .focused
                    );
                    if std::env::var_os("SHADCN_EMPTY_SCALES").is_some() {
                        ui.invoke_command(CAPTURE_SCALES).await?;
                        ui.wait_for_id("scale-capture").checked(true).await?;
                    }
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(Demo { window })
        .on_message::<CaptureScales>(|_, app, _| {
            let recipe = style();
            let name = if recipe == Style::Vega {
                "vega"
            } else {
                "nova"
            };
            for (dpi, scale) in [(100, 1.), (125, 1.25), (150, 1.5), (200, 2.)] {
                let image =
                    app.window
                        .capture_widget(CaptureSize::new(WIDTH, HEIGHT, scale)?, |ctx| {
                            let mut scene = Scene::build(ctx)?;
                            fixture::populate(&mut scene.root, recipe)?;
                            // A live window commits nested dynamic fixtures over successive frames.
                            // Settle the same child queue before capturing the independent GPU scene.
                            frames::idle(scene.as_mut(), ctx, (WIDTH as f32, HEIGHT as f32))?;
                            Ok(scene)
                        })?;
                image.save(format!("artifacts/native-empty-{name}-{dpi}.png"))?;
            }
            app.window.get_widget_mut().unwrap().captured.set(true);
            Ok(())
        })
        .run(())
}
