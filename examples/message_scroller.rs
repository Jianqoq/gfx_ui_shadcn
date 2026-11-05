//! Real native Message Scroller viewport, paint, and input acceptance.
#[path = "message_scroller/capture.rs"]
mod capture;
#[path = "support/message_scroller_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
fn choice() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or("nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or("light".into()),
    )
}
impl WidgetInit for fixture::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = choice();
        self.configure(
            ctx,
            &Theme::new(
                if mode == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if style == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            ),
            std::env::var_os("SHADCN_CAPTURE").is_some(),
        )
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Message Scroller".into(),
        width: 900,
        height: 650,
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
            AutomationScenario::new("native-message-scroller")
                .step("Message Scroller viewport and real input", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
