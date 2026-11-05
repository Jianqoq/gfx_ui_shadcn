#[path = "combobox_anchor/capture.rs"]
mod capture;
#[path = "combobox_anchor/fixture.rs"]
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
fn bare() -> bool {
    std::env::var_os("SHADCN_ANCHOR_BARE").is_some()
}
fn suffix() -> &'static str {
    if bare() { "-bare" } else { "" }
}
fn choice() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}
impl WidgetInit for fixture::Case {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (s, m) = choice();
        self.configure(
            ctx,
            &Theme::new(
                if m == "dark" { Mode::Dark } else { Mode::Light },
                if s == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            ),
        )
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Case>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Combobox".into(),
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
            AutomationScenario::new("native-combobox-anchor")
                .step("Explicit native geometry anchor", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
