//! Actual pinned Badge composition for native selection-ink acceptance.
#[path = "selection_ink/capture.rs"]
mod capture;
#[path = "selection_ink/scene.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        macros::app,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Selection ink".into(),
        width: 360,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("selection-ink")
                .step("Prepared Badge glyph selection", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
