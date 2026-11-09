//! Actual native windows for the public Slider Root accessibility contract.
#[path = "../tests/support/slider_accessibility.rs"]
mod fixture;
#[path = "slider_accessibility/capture.rs"]
mod slider_accessibility_capture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "referenced-label".into()),
    )
}
#[component(hierarchy:root {case status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    case: fixture::Case,
    #[child]
    status: Rect,
    #[default(State::new(String::new()))]
    status_value: State<String>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(authored) = &self.case.authored {
            self.status_value
                .set_if_changed(authored.state_json(&self.case.slider)?.to_string());
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../tests/fixtures/slider-accessibility-cases.json"
        ))?;
        let spec = cases
            .iter()
            .find(|s| s["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown accessibility case {name}"))?;
        let theme = Theme::new(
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
        );
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .automation_id("scene");
        self.case.configure(ctx, &theme, &spec["initial"])?;
        self.case
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.));
        self.status
            .width(px(1.))
            .height(px(1.))
            .automation_id("status")
            .semantic_value(&self.status_value)
            .color(gfx_ui::Color::TRANSPARENT);
        let commands: Vec<_> = spec["changes"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, op)| {
                let authored = self.case.authored.as_ref().unwrap().clone();
                let patch = op["patch"].clone();
                Command::new(
                    format!("slider-accessibility.patch.{i}"),
                    "Publish public Root properties",
                    move |_| {
                        authored.apply(&patch);
                        Ok(())
                    },
                )
            })
            .collect();
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Slider accessibility".into(),
        width: 600,
        height: 400,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("slider-accessibility").step(
                "Public Root naming and relations",
                slider_accessibility_capture::capture,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
