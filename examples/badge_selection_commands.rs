//! Shared Badge selection using real prepared text buffers and owner-scoped pointer input.
#[path = "badge_selection_commands/capture.rs"]
mod capture;
#[path = "badge_selection_commands/pointer.rs"]
mod pointer;
#[path = "badge_selection_commands/scene.rs"]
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
        title: "shadcn/ui - Shared Badge selection".into(),
        width: 400,
        height: 180,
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
            AutomationScenario::new("badge-selection-commands")
                .step("Shared pointer and input ownership", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
