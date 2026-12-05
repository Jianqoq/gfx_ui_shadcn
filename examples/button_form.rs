//! Real-window acceptance for native Button submitters and reset buttons.
use gfx_ui_shadcn::{
    button::{Button, ButtonContent, ButtonEvents, ButtonFormProps, ButtonProps, ButtonType},
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        core::event::BUBBLE_ACTIVATED,
        elements::{DynChildren, Text},
        ids::ElementId,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    input::{Input, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[derive(Clone)]
struct Trace {
    history: Rc<RefCell<Vec<Value>>>,
    cancels: Rc<Cell<u32>>,
    readout: State<String>,
}

impl Trace {
    fn new() -> Self {
        Self {
            history: Rc::default(),
            cancels: Rc::default(),
            readout: State::new(String::new()),
        }
    }

    fn publish(&self) {
        self.readout.set(
            json!({
                "history": &*self.history.borrow(),
                "cancels": self.cancels.get(),
            })
            .to_string(),
        );
    }
}

#[component(hierarchy:root {form external custom})]
struct Fixture {
    #[child]
    root: DynChildren,
    #[child]
    form: Form,
    #[child]
    external: ButtonContent,
    #[child]
    custom: Button,
}

impl WidgetInit for Fixture {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = parameters();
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
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .gap(px(8.))
            .automation_id("state");
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.form
            .root
            .flex_direction(flex_column())
            .width(px(250.))
            .gap(px(8.));

        let trace = Trace::new();
        trace.publish();
        self.root.semantic_value(&trace.readout);
        let owner = self.form.context();
        let external_id = self.external.id();
        let primary = Rc::new(Cell::<Option<ElementId>>::new(None));
        let submitter = primary.clone();
        let submits = trace.clone();
        self.form.configure(
            ctx,
            FormProps::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    let button = event.submitter().expect("native submitter");
                    let name = if button == external_id {
                        "external"
                    } else {
                        assert_eq!(Some(button), submitter.get());
                        "submit"
                    };
                    submits
                        .history
                        .borrow_mut()
                        .push(json!({"submitter": name, "data": data.entries}));
                    submits.publish();
                    Ok(())
                })),
                ..Default::default()
            },
        )?;

        let controls = self.form.root.handle();
        let input = |name: &'static str, init: &'static str, required| {
            let (theme, owner) = (theme.clone(), owner.clone());
            controls.push_with::<Input, _>(move |input, ctx| {
                let state = InputState::new(init);
                state.required.set(required);
                input.configure(
                    ctx,
                    &theme,
                    &state,
                    InputProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    Default::default(),
                )?;
                input.automation_id(name);
                owner.bind(ctx, input.as_ref(), FieldProps { name: Some(name) })?;
                Ok(())
            })
        };
        input("before", "alpha", true)?;
        let normal_theme = theme.clone();
        controls.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &normal_theme,
                ButtonProps {
                    label: "Ordinary",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id("ordinary");
            Ok(())
        })?;
        let blocker_theme = theme.clone();
        let (blocker, _) = controls.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &blocker_theme,
                ButtonProps {
                    label: "Blocked",
                    disabled: Some(&StateCell::new(true)),
                    form: ButtonFormProps {
                        button_type: ButtonType::Submit,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id("blocked");
            Ok(())
        })?;
        self.form.root.on_activated(ctx, move |event| {
            event.prevent_default();
            trace.cancels.set(trace.cancels.get() + 1);
            trace.publish();
            Ok(())
        });
        let cancel_theme = theme.clone();
        let (cancel, _) = controls.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &cancel_theme,
                ButtonProps {
                    label: "Cancel",
                    form: ButtonFormProps {
                        button_type: ButtonType::Submit,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id("cancel");
            button.root.bubble(BUBBLE_ACTIVATED);
            Ok(())
        })?;
        let submit_visible = StateCell::new(true);
        let visibility = submit_visible.clone();
        let submit_theme = theme.clone();
        controls.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &submit_theme,
                ButtonProps {
                    label: "Open",
                    form: ButtonFormProps {
                        button_type: ButtonType::Submit,
                        name: Some("action"),
                        value: "open",
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id("submit").visible(&visibility);
            primary.set(Some(button.id()));
            Ok(())
        })?;
        input("after", "omega", false)?;
        let reset_theme = theme.clone();
        controls.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &reset_theme,
                ButtonProps {
                    label: "Reset",
                    form: ButtonFormProps {
                        button_type: ButtonType::Reset,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id("reset");
            Ok(())
        })?;
        for (command, id) in [("remove-blocker", blocker), ("remove-cancel", cancel)] {
            let controls = controls.clone();
            ctx.register_command(
                self.id(),
                &Command::new(command, command, move |_| {
                    controls.remove(id)?;
                    Ok(())
                }),
            )?;
        }

        ctx.register_command(
            self.id(),
            &Command::new("hide-submit", "Hide submit", move |_| {
                submit_visible.set(false);
                Ok(())
            }),
        )?;

        self.external.configure(
            ctx,
            &theme,
            ButtonProps {
                accessible_name: Some("External"),
                form: ButtonFormProps {
                    owner: Some(&owner),
                    button_type: ButtonType::Submit,
                    name: Some("action"),
                    value: "outside",
                    no_validate: true,
                },
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.external
            .content
            .handle()
            .push_with::<Text, _>(|label, _| {
                label.text("External".to_owned());
                Ok(())
            })?;
        self.external.automation_id("external");
        self.custom.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Custom",
                native_button: false,
                form: ButtonFormProps {
                    owner: Some(&owner),
                    button_type: ButtonType::Submit,
                    ..Default::default()
                },
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.custom.automation_id("custom");
        Ok(())
    }
}

fn parameters() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

async fn check(ui: &UiAutomation, expected: &Value, phase: &str) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let editor = snapshot.unique_node_by_automation_id("before").unwrap();
    let state = snapshot.unique_node_by_automation_id("state").unwrap();
    let Some(AutomationValue::Text(value)) = &state.value else {
        anyhow::bail!("missing form readout");
    };
    let Some(AutomationValue::Text(before)) = &editor.value else {
        anyhow::bail!("missing input value");
    };
    let mut actual: Value = serde_json::from_str(value)?;
    actual["before"] = json!(before);
    if expected[phase].get("focused").is_some() {
        actual["focused"] = json!(editor.focused);
    }
    assert_eq!(actual, expected[phase], "{phase}");
    Ok(())
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let expected: Value =
        serde_json::from_str(include_str!("../tests/fixtures/button-form-browser.json"))?;
    let phases = &expected["phases"];
    let editor = ui.find_by_id("before").await?;
    let enter = Key::Named(NamedKey::Enter);
    ui.find_by_id("ordinary").await?.click().await?;
    ui.find_by_id("custom").await?.click().await?;
    check(&ui, phases, "ordinary").await?;
    editor.focus().await?;
    ui.press_key(enter.clone()).await?;
    check(&ui, phases, "blocked").await?;
    ui.invoke_command("remove-blocker").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.press_key(enter.clone()).await?;
    check(&ui, phases, "canceled").await?;
    ui.invoke_command("remove-cancel").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.press_key(enter.clone()).await?;
    check(&ui, phases, "implicit").await?;
    let submit = ui.find_by_id("submit").await?;
    submit.click().await?;
    check(&ui, phases, "explicit").await?;
    editor.set_value("").await?;
    submit.click().await?;
    check(&ui, phases, "invalid").await?;
    ui.find_by_id("external").await?.click().await?;
    check(&ui, phases, "external").await?;
    ui.find_by_id("reset").await?.click().await?;
    check(&ui, phases, "reset").await?;
    ui.invoke_command("hide-submit").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    assert!(!submit.exists().await?);
    editor.focus().await?;
    ui.press_key(enter).await?;
    check(&ui, phases, "hidden").await?;
    let (style, mode) = parameters();
    println!("Button form verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Button form behavior".into(),
        width: 480,
        height: 480,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-form").step("form actions", verify),
    );
    AppRunner::new(App { window }).run(())
}
