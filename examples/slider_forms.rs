//! Real native Slider/form ownership and reset acceptance against the official source sequence.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    direction::Direction,
    form::{FieldProps, Form, FormEvents, FormProps},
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
use serde_json::{Value, json};
use std::rc::Rc;
#[path = "slider_forms/capture.rs"]
mod capture;
#[path = "../src/slider/fixtures.rs"]
mod fixtures;
fn choice() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "array".into()),
    )
}
#[component(hierarchy:root {primary other slider reset status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    primary: Form,
    #[child]
    other: Form,
    #[child]
    slider: Slider,
    #[child]
    reset: Button,
    #[child]
    status: Rect,
    #[default(None)]
    log: Option<fixtures::Events>,
    #[default(State::new("risk".to_owned()))]
    field_name: State<String>,
    #[default(StateCell::new(false))]
    other_owner: StateCell<bool>,
    #[default(None)]
    bound: Option<(bool, String)>,
    #[default(false)]
    controlled: bool,
    #[default(State::new("{}".to_owned()))]
    text: State<String>,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(log) = &self.log else {
            return Ok(());
        };
        let name = self.field_name.get_ref().clone();
        let association = (self.other_owner.get_val(), name.clone());
        if self.bound.as_ref() != Some(&association) {
            let owner = if association.0 {
                self.other.context()
            } else {
                self.primary.context()
            };
            owner.bind(ctx, self.slider.as_ref(), FieldProps { name: Some(&name) })?;
            self.bound = Some(association);
        }
        let snapshot = self.slider.context().snapshot()?;
        let form = self.slider.context().form_snapshot(Some(&name))?;
        let primary = self.primary.context();
        let other = self.other.context();
        self.text.set_if_changed(json!({
            "forms":{"primary":{"entries":primary.data(ctx)?.entries,"valid":primary.check_validity(ctx)?},
                     "other":{"entries":other.data(ctx)?.entries,"valid":other.check_validity(ctx)?}},
            "input_values":form.input_values,"will_validate":form.will_validate,
            "events":log.borrow().clone(),
            "controlled":if self.controlled {fixtures::json_value(&snapshot.value)} else {Value::Null},
            "disabled":snapshot.disabled
        }).to_string());
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, name) = choice();
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../tests/fixtures/slider-form-cases.json"))?;
        let spec = cases
            .iter()
            .find(|s| s["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown Slider form case {name}"))?;
        let (state, events, log, _) = fixtures::fixture(spec);
        let theme = Theme::new(
            Mode::Light,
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
            SliderProps {
                accessible_name: "Risk",
                ..Default::default()
            },
            events,
        )?;
        self.slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(px(320.))
            .automation_id("slider");
        self.slider.control_mut().automation_id("control");
        for (form, id) in [(&self.primary, "primary"), (&self.other, "other")] {
            let log = log.clone();
            form.configure(
                ctx,
                FormProps::default(),
                FormEvents {
                    on_reset: Some(Rc::new(move |_| {
                        log.borrow_mut().push(json!({"kind":"reset","owner":id}));
                        Ok(())
                    })),
                    ..Default::default()
                },
            )?;
        }
        self.field_name
            .set(spec["fieldName"].as_str().unwrap_or("risk").to_owned());
        self.controlled = spec["controlled"].is_string();
        self.log = Some(log);
        self.status
            .automation_id("status")
            .semantic_value(&self.text)
            .width(px(1.))
            .height(px(1.));
        let (primary, other, owner) = (
            self.primary.context(),
            self.other.context(),
            self.other_owner.clone(),
        );
        self.reset.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Reset",
                ..Default::default()
            },
            ButtonEvents::new(move |event| {
                if owner.get_val() {
                    other.reset(event)?;
                } else {
                    primary.reset(event)?;
                }
                Ok(())
            }),
        )?;
        self.reset
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(288.))
            .automation_id("reset");
        let mut commands = Vec::new();
        let name = self.field_name.clone();
        let redraw = self.root.get_base().get_redraw_signal();
        commands.push(gfx_ui::Command::new(
            "slider-form.rename",
            "Rename the native field",
            move |_| {
                name.set("renamed".into());
                redraw.set(true);
                Ok(())
            },
        ));
        for (id, disabled) in [("disabled", true), ("enabled", false)] {
            let flag = state.disabled.clone();
            commands.push(gfx_ui::Command::new(
                format!("slider-form.{id}"),
                "Change Slider participation",
                move |_| {
                    flag.set(disabled);
                    Ok(())
                },
            ));
        }
        for (id, other) in [("other", true), ("primary", false)] {
            let owner = self.other_owner.clone();
            let redraw = self.root.get_base().get_redraw_signal();
            commands.push(gfx_ui::Command::new(
                format!("slider-form.{id}"),
                "Change native form association",
                move |_| {
                    owner.set(other);
                    redraw.set(true);
                    Ok(())
                },
            ));
        }
        let scale = state.scale.clone();
        commands.push(gfx_ui::Command::new(
            "slider-form.step-update",
            "Change allowed Slider step",
            move |_| {
                let current = scale.get_val();
                scale.set(SliderScale {
                    step: current.step * 2.,
                    ..current
                });
                Ok(())
            },
        ));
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
        title: "Native shadcn Slider form acceptance".into(),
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
            AutomationScenario::new("slider-forms")
                .step("Official form/reset sequence", capture::capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
