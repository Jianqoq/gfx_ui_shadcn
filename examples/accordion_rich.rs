//! Actual native Accordion with custom rich caption and automatically styled Panel descendants.
#[path = "support/capture.rs"]
mod capture;
#[path = "accordion_rich/fixture.rs"]
mod fixture;
#[path = "accordion_rich/scenario.rs"]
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
        title: "shadcn/ui - Rich Accordion".into(),
        width: 760,
        height: 650,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(1, scenario::acceptance());
    }
    AppRunner::new(Demo { window }).run(())
}
