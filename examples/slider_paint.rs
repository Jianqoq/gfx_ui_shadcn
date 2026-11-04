//! Actual platform focus, overlap targeting and paint acceptance; no source-derived native state.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    slider::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
#[path = "slider_paint/capture.rs"]
mod capture;
#[path = "slider_paint/press_capture.rs"]
mod press_capture;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "overlap".into()),
    )
}
#[component(hierarchy:root {before slider after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    slider: Slider,
    #[child]
    after: Button,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../tests/fixtures/slider-paint-cases.json"))?;
        let spec = cases
            .iter()
            .find(|c| c["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown paint case"))?;
        let value = if let Some(array) = spec["defaultValue"].as_array() {
            SliderValue::Array(array.iter().map(|v| v.as_f64().unwrap()).collect())
        } else {
            SliderValue::Scalar(spec["defaultValue"].as_f64().unwrap())
        };
        let state = SliderState::new(value);
        state.disabled.set(spec["disabled"] == true);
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
            .color(theme.tokens.get_val().background);
        self.slider.configure(
            ctx,
            &theme,
            &state,
            SliderProps::default(),
            SliderEvents::default(),
        )?;
        self.slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(px(320.))
            .automation_id("slider");
        self.slider.control_mut().automation_id("control");
        for (button, name, x) in [
            (&mut self.before, "Before", 24.),
            (&mut self.after, "After", 120.),
        ] {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: name,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(240.))
                .automation_id(name.to_lowercase());
        }
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for (name, value) in [("disable", true), ("enable", false)] {
                let disabled = state.disabled.clone();
                ctx.register_command(
                    owner,
                    &gfx_ui::Command::new(
                        format!("slider-paint.{name}"),
                        "Update native disabled state",
                        move |_| {
                            disabled.set(value);
                            Ok(())
                        },
                    ),
                )?;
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
        title: "Native shadcn Slider paint acceptance".into(),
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
        let pressed = std::env::var("SHADCN_SLIDER_PHASESET").as_deref() == Ok("press");
        window = if pressed {
            window.spawn_automation_test(
                1,
                AutomationScenario::new("slider-press").step(
                    "Primary and non-primary pointer paint",
                    press_capture::capture,
                ),
            )
        } else {
            window.spawn_automation_test(
                1,
                AutomationScenario::new("slider-paint")
                    .step("Official focus and pointer sequence", capture::capture),
            )
        };
    }
    AppRunner::new(Demo { window }).run(())
}
