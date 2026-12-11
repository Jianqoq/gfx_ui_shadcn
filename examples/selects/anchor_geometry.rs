use super::{Scene, anchor_geometry};
use gfx_ui_shadcn::gfx_ui::{
    Command,
    app::Window,
    automation::AutomationScenario,
    build::{BuildContext, Widget},
    elements::DynChildren,
    rendering::capture::CaptureSize,
};
use std::time::Duration;

const COMMAND: &str = "select.check-anchor-geometry";
const STATUS: &str = "select-anchor-geometry";

pub struct Capture(&'static str);

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_SELECT_ANCHOR_GEOMETRY").is_some()
}

pub fn register(scene: &mut Scene, ctx: &mut BuildContext) -> anyhow::Result<()> {
    scene
        .root
        .automation_id(STATUS)
        .semantic_checked(&scene.anchor_geometry_checked);
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        "vega"
    } else {
        "nova"
    };
    ctx.register_command(
        scene.id(),
        &Command::new(COMMAND, "Compare Select anchor geometry", move |event| {
            event.sender().send(Capture(style))?;
            Ok(())
        }),
    )?;
    Ok(())
}

pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-anchor-geometry").step(
        "compare popup layout at browser scaling factors",
        move |ui| async move {
            ui.invoke_command(COMMAND).await?;
            ui.wait_for_id(STATUS)
                .checked(true)
                .timeout(Duration::from_secs(25))
                .await?;
            println!("{style} Select anchor geometry matches Chromium at all four backing scales");
            Ok(())
        },
    )
}

pub fn check(window: &mut Window<Scene>, request: &Capture) -> anyhow::Result<()> {
    let mut differences = Vec::new();
    for case in anchor_geometry::cases()
        .into_iter()
        .filter(|case| case.style == request.0)
    {
        let result = window.capture_widget(
            CaptureSize::new(anchor_geometry::WIDTH, anchor_geometry::HEIGHT, case.scale)?,
            |ctx| {
                let mut root = DynChildren::build(ctx)?;
                anchor_geometry::measure(root.as_mut(), ctx, &case)?;
                Ok(root)
            },
        );
        if let Err(error) = result {
            differences.push(error.to_string());
        }
    }
    anyhow::ensure!(differences.is_empty(), "{}", differences.join("\n"));
    window
        .get_widget_mut()
        .unwrap()
        .anchor_geometry_checked
        .set(true);
    Ok(())
}
