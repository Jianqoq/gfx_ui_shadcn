//! Actual-window geometry after late thumb mounts, removal, zero sizes and orientation changes.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell},
    },
    slider::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::cell::Cell;
#[path = "slider_lifecycle/capture.rs"]
mod capture;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "late-pair".into()),
    )
}
fn authored(value: &Value) -> SliderValue {
    if let Some(array) = value.as_array() {
        SliderValue::Array(array.iter().map(|v| v.as_f64().unwrap()).collect())
    } else {
        SliderValue::Scalar(value.as_f64().unwrap())
    }
}
#[component(hierarchy:root {slider})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    slider: Slider,
    #[default(StateCell::new(gfx_ui::lib::taffy::Dimension::length(320.)))]
    width: StateCell<gfx_ui::lib::taffy::Dimension>,
    #[default(StateCell::new(gfx_ui::lib::taffy::Dimension::auto()))]
    height: StateCell<gfx_ui::lib::taffy::Dimension>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../tests/fixtures/slider-lifecycle-cases.json"
        ))?;
        let spec = cases
            .into_iter()
            .find(|s| s["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown lifecycle case {name}"))?;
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
        let state = SliderState::controlled(State::new(authored(&spec["initial"]["value"])));
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("scene");
        self.slider.configure(
            ctx,
            &theme,
            &state,
            SliderProps::default(),
            SliderEvents::default(),
        )?;
        self.width.set(gfx_ui::lib::taffy::Dimension::length(
            spec["initial"]["width"].as_f64().unwrap() as f32,
        ));
        self.slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(&self.width)
            .height(&self.height)
            .automation_id("slider");
        self.slider.control_mut().automation_id("control");
        self.slider.track_mut().automation_id("track");
        self.slider.indicator_mut().automation_id("range");
        let width = self.width.clone();
        let height = self.height.clone();
        let index = Cell::new(0);
        let authored_height = Cell::new(200.);
        let command = gfx_ui::Command::new(
            "slider-lifecycle.next",
            "Publish next authored lifecycle change",
            move |_| {
                let change = spec["changes"]
                    .get(index.get())
                    .ok_or_else(|| anyhow::anyhow!("No remaining lifecycle change"))?;
                index.set(index.get() + 1);
                if change.get("value").is_some() {
                    state.set_value(authored(&change["value"]));
                }
                if let Some(value) = change["width"].as_f64() {
                    width.set(gfx_ui::lib::taffy::Dimension::length(value as f32));
                }
                if let Some(value) = change["height"].as_f64() {
                    authored_height.set(value);
                }
                if let Some(value) = change["orientation"].as_str() {
                    state.orientation.set(if value == "vertical" {
                        SliderOrientation::Vertical
                    } else {
                        SliderOrientation::Horizontal
                    });
                }
                height.set(
                    if state.orientation.get_val() == SliderOrientation::Vertical {
                        gfx_ui::lib::taffy::Dimension::length(authored_height.get() as f32)
                    } else {
                        gfx_ui::lib::taffy::Dimension::auto()
                    },
                );
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            event.build_context()?.register_command(owner, &command)?;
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
        title: "Native Slider lifecycle acceptance".into(),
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
            AutomationScenario::new("slider-lifecycle")
                .step("Late mounts and resize", capture::capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
