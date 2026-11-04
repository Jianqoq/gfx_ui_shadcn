//! Actual-window Select hidden-input, independent trigger and Portal scope acceptance.
#[path = "select_fieldset/capture.rs"]
mod capture;
#[path = "support/select_fieldset_fixture.rs"]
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
use serde_json::Value;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SELECT_FIELDSET").unwrap_or_else(|_| "single-body".into()),
    )
}
impl WidgetInit for fixture::Case {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../tests/fixtures/select-fieldset-cases.json"))?;
        let spec = cases
            .iter()
            .find(|s| s["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown Select/FieldSet case: {name}"))?;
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
            spec,
        )
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Case>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Select in FieldSet".into(),
        width: 600,
        height: 540,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-select-fieldset")
                .step("official independent Select scopes", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
