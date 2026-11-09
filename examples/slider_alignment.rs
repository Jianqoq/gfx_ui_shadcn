//! Real native windows for the official three-mode Slider alignment and pointer matrix.
#[path = "../tests/support/slider_alignment.rs"]
mod authored;
#[path = "slider_alignment/capture.rs"]
mod capture;
use gfx_ui_shadcn::{
    direction::DirectionProvider,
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
    slider::Slider,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "center-range".into()),
    )
}
#[component(hierarchy:root {scope status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<Slider>,
    #[child]
    status: Rect,
    #[default(None)]
    authored: Option<authored::Authored>,
    #[default(Rc::new(RefCell::new(Vec::new())))]
    events: Rc<RefCell<Vec<Value>>>,
    #[default(State::new(String::new()))]
    status_value: State<String>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(authored) = &self.authored {
            self.status_value.set_if_changed(
                authored
                    .read(&self.scope.root.context(), &self.events)?
                    .to_string(),
            );
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../tests/fixtures/slider-alignment-cases.json"
        ))?;
        let case = cases
            .iter()
            .find(|c| c["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown alignment case {name}"))?;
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
            .color(theme.tokens.get_val().background)
            .automation_id("scene");
        let authored = authored::Authored::new(&case["initial"]);
        authored.configure(ctx, self.scope.as_mut(), &theme, self.events.clone())?;
        self.status
            .width(px(1.))
            .height(px(1.))
            .color(gfx_ui::Color::TRANSPARENT)
            .automation_id("status")
            .semantic_value(&self.status_value);
        let mut commands = Vec::new();
        for (index, op) in case["changes"].as_array().unwrap().iter().enumerate() {
            if let Some(patch) = op.get("patch") {
                let patch = patch.clone();
                let authored = authored.clone();
                commands.push(Command::new(
                    format!("slider-alignment.patch.{index}"),
                    "Publish Slider properties",
                    move |_| {
                        authored.apply(&patch);
                        Ok(())
                    },
                ));
            }
        }
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        self.authored = Some(authored);
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Slider alignment".into(),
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
            AutomationScenario::new("slider-alignment")
                .step("Source-aligned geometry and real input", capture::capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
