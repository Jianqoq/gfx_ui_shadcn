//! Actual native/browser direction context and consumer acceptance.
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        macros::app,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[path = "support/capture.rs"]
mod capture;
#[path = "support/direction_fixture.rs"]
mod fixture;
#[path = "directions/scenario.rs"]
mod scenario;
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Direction".into(),
        width: 640,
        height: 620,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            "vega"
        } else {
            "nova"
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            "dark"
        } else {
            "light"
        };
        window = window.spawn_automation_test(
            1,
            scenario::acceptance(
                style,
                mode,
                std::env::var_os("SHADCN_DIRECTION_FRAGMENT").is_some(),
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
