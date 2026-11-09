//! Actual native source-inner customization, live bindings and lifecycle acceptance.
#[path = "support/capture.rs"]
mod capture;
#[path = "accordion_style/fixture.rs"]
mod fixture;
#[path = "accordion_style/scenario.rs"]
mod scenario;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        macros::app,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Accordion part styles".into(),
        width: 760,
        height: 580,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            if std::env::var_os("SHADCN_FOCUS_EDGE").is_some() {
                scenario::focus_reentry()
            } else {
                scenario::acceptance()
            },
        );
    }
    AppRunner::new(Demo { window }).run(())
}
