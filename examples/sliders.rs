//! Real native input acceptance for the pinned Slider cases, independent of browser execution.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Empty, Rect},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell},
    },
    slider::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
#[path = "sliders/capture.rs"]
mod capture;
#[path = "../src/slider/fixtures.rs"]
mod fixtures;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "range".into()),
    )
}
fn flip(d: Direction) -> Direction {
    if d == Direction::Rtl {
        Direction::Ltr
    } else {
        Direction::Rtl
    }
}
fn direction(d: Direction) -> &'static str {
    if d == Direction::Rtl { "rtl" } else { "ltr" }
}
#[component(hierarchy:root {context css resize disabled external})]
struct Actions {
    #[child]
    root: Empty,
    #[child]
    context: Button,
    #[child]
    css: Button,
    #[child]
    resize: Button,
    #[child]
    disabled: Button,
    #[child]
    external: Button,
}
#[component(hierarchy:root {scope actions status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<Slider>,
    #[child]
    actions: Actions,
    #[child]
    status: Rect,
    #[default(None)]
    report: Option<SliderContext>,
    #[default(None)]
    context: Option<StateCell<Direction>>,
    #[default(None)]
    log: Option<fixtures::Events>,
    #[default(false)]
    controlled: bool,
    #[default(StateCell::new(gfx_ui::lib::taffy::Dimension::length(320.)))]
    extent: StateCell<gfx_ui::lib::taffy::Dimension>,
    #[default(State::new("{}".to_owned()))]
    text: State<String>,
}
impl Scene {
    fn prepare(&mut self, _ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let (Some(c), Some(context), Some(log)) = (&self.report, &self.context, &self.log) {
            let s = c.snapshot()?;
            let value = json!({"events":log.borrow().clone(),"controlled":if self.controlled {fixtures::json_value(&s.value)} else {Value::Null},
                "css":direction(s.css_direction),"context":direction(context.get_val()),"orientation":if s.orientation==SliderOrientation::Vertical {"vertical"} else {"horizontal"},
                "disabled":s.disabled,"dragging":s.dragging});
            self.text.set_if_changed(value.to_string());
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../tests/fixtures/slider-cases.json"))?;
        let spec = cases
            .iter()
            .find(|c| c["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown Slider case {name}"))?;
        let (state, events, log, dir) = fixtures::fixture(spec);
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
        let context = StateCell::new(dir);
        self.scope.configure(ctx, Some(&context))?;
        let vertical = state.orientation.get_val() == SliderOrientation::Vertical;
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let slider = &mut self.scope.root;
        slider.configure(
            ctx,
            &theme,
            &state,
            SliderProps {
                accessible_name: "Risk",
                ..Default::default()
            },
            events,
        )?;
        slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(px(if vertical { 32. } else { 320. }))
            .automation_id("slider");
        if vertical {
            slider.height(px(200.));
        }
        slider.control_mut().automation_id("control");
        slider.track_mut().automation_id("track");
        slider.indicator_mut().automation_id("range");
        // Own the published dimension directly. A borrowed temporary DerivedCell retains
        // its output but drops its producer, so the Resize action could not update layout.
        self.extent
            .set(gfx_ui::lib::taffy::Dimension::length(if vertical {
                200.
            } else {
                320.
            }));
        if vertical {
            slider.height(&self.extent);
        } else {
            slider.width(&self.extent);
        }
        self.report = Some(slider.context());
        self.log = Some(log);
        self.context = Some(context.clone());
        self.controlled = spec["controlled"].is_string();
        self.status
            .automation_id("status")
            .semantic_value(&self.text)
            .width(px(1.))
            .height(px(1.));
        let css = state.css_direction.clone();
        let disabled = state.disabled.clone();
        let source = state.clone();
        let controlled = self.controlled;
        self.actions.context.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Context",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                context.set(flip(context.get_val()));
                Ok(())
            }),
        )?;
        self.actions.css.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "CSS",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                css.set(Some(flip(css.get_val().unwrap_or_default())));
                Ok(())
            }),
        )?;
        let extent = self.extent.clone();
        self.actions.resize.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Resize",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                extent.set(gfx_ui::lib::taffy::Dimension::length(if vertical {
                    120.
                } else {
                    240.
                }));
                Ok(())
            }),
        )?;
        self.actions.disabled.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Disabled",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                disabled.set(!disabled.get_val());
                Ok(())
            }),
        )?;
        self.actions.external.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "External",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                if controlled {
                    source.set_value(if matches!(source.value(), Some(SliderValue::Array(_))) {
                        SliderValue::Array(vec![15., 85.])
                    } else {
                        SliderValue::Scalar(55.)
                    });
                }
                Ok(())
            }),
        )?;
        self.actions
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(288.))
            .gap(px(8.));
        for (button, id) in [
            (&mut self.actions.context, "context"),
            (&mut self.actions.css, "css"),
            (&mut self.actions.resize, "resize"),
            (&mut self.actions.disabled, "disabled"),
            (&mut self.actions.external, "external"),
        ] {
            button.automation_id(id);
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct SliderApp {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native shadcn Slider acceptance".into(),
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
            AutomationScenario::new("sliders")
                .step("Source Slider interaction sequence", capture::capture),
        );
    }
    AppRunner::new(SliderApp { window }).run(())
}
