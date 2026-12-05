//! Real-window comparison for a native Button rendered on its supplied root.
use gfx_ui_shadcn::{
    button::{
        ButtonEvents, ButtonFormProps, ButtonLayout, ButtonProps, ButtonRender, ButtonRenderProps,
        ButtonSize, ButtonStyle, ButtonType, ButtonVariant,
    },
    form::{Form, FormEvents, FormProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc, time::Duration};

#[derive(Clone)]
struct Trace {
    events: Rc<RefCell<Vec<String>>>,
    value: State<String>,
}

impl Trace {
    fn push(&self, event: impl Into<String>) {
        self.events.borrow_mut().push(event.into());
        self.publish();
    }

    fn clear(&self) {
        self.events.borrow_mut().clear();
        self.publish();
    }

    fn publish(&self) {
        self.value
            .set(serde_json::to_string(&*self.events.borrow()).unwrap());
    }
}

struct AuthoredPadding;
impl ButtonStyle for AuthoredPadding {
    fn metrics(&self, _: ButtonSize, mut recipe: ButtonLayout) -> ButtonLayout {
        recipe.padding_left = 24.0;
        recipe.padding_right = 20.0;
        recipe
    }
}

struct FixtureState {
    theme: Theme,
    trace: Trace,
    wide: StateCell<bool>,
    ordinary: StateCell<bool>,
    applied: Option<(bool, bool)>,
}

#[component(hierarchy:root {form native custom}, prepare:prepare)]
struct Fixture {
    #[child]
    root: DynChildren,
    #[child]
    form: Form,
    #[child]
    native: ButtonRender,
    #[child]
    custom: ButtonRender,
    #[default(None)]
    state: Option<FixtureState>,
}

impl Fixture {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(state) = &mut self.state else {
            return Ok(());
        };
        let roomy = state.wide.get_val();
        let ordinary = state.ordinary.get_val();
        if state.applied == Some((roomy, ordinary)) {
            return Ok(());
        }
        let owner = self.form.context();
        let trace = state.trace.clone();
        self.native.configure_with_style(
            ctx,
            &state.theme,
            ButtonRenderProps {
                button: ButtonProps {
                    accessible_name: Some("Archive"),
                    variant: if roomy {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    },
                    size: if roomy {
                        ButtonSize::Lg
                    } else {
                        ButtonSize::Sm
                    },
                    ..Default::default()
                },
                authored_form: Some(ButtonFormProps {
                    owner: Some(&owner),
                    button_type: if ordinary {
                        ButtonType::Button
                    } else {
                        ButtonType::Submit
                    },
                    name: Some("intent"),
                    value: "archive",
                    ..Default::default()
                }),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                trace.push("button:native");
                Ok(())
            }),
            AuthoredPadding,
        )?;
        state.applied = Some((roomy, ordinary));
        Ok(())
    }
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
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.0))
            .automation_id("trace");
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let trace = Trace {
            events: Rc::default(),
            value: State::new("[]".to_owned()),
        };
        self.root.semantic_value(&trace.value);
        let cancel = StateCell::new(false);
        let pointer_policy = cancel.clone();
        let authored = trace.clone();
        self.native.root.on_activated(ctx, move |event| {
            authored.push("authored:native");
            if pointer_policy.get_val() {
                event.prevent_default();
            }
            Ok(())
        });
        self.native.root.automation_id("native");
        self.native.root.handle().push_with::<Text, _>(|text, _| {
            text.text("Archive".to_owned());
            Ok(())
        })?;
        let submitted = trace.clone();
        let id = self.native.root.id();
        self.form.configure(
            ctx,
            FormProps::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    assert_eq!(event.submitter(), Some(id));
                    submitted.push(format!(
                        "submit:native:{}",
                        serde_json::to_string(&data.entries)?
                    ));
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let disabled = StateCell::new(false);
        let custom = trace.clone();
        self.custom.configure(
            ctx,
            &theme,
            ButtonRenderProps {
                button: ButtonProps {
                    accessible_name: Some("Custom action"),
                    native_button: false,
                    disabled: Some(&disabled),
                    ..Default::default()
                },
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                custom.push("button:custom");
                Ok(())
            }),
        )?;
        self.custom.root.automation_id("custom");
        self.custom.root.handle().push_with::<Text, _>(|text, _| {
            text.text("Custom action".to_owned());
            Ok(())
        })?;
        let command_owner = self.id();
        let wide = StateCell::new(false);
        let state = wide.clone();
        ctx.register_command(
            command_owner,
            &Command::new("wide", "Change recipe", move |event| {
                state.set(true);
                event.request_redraw();
                Ok(())
            }),
        )?;
        let cancel_default = cancel.clone();
        ctx.register_command(
            command_owner,
            &Command::new("cancel", "Cancel native default", move |_| {
                cancel_default.set(true);
                Ok(())
            }),
        )?;
        ctx.register_command(
            command_owner,
            &Command::new("disable", "Disable custom root", move |_| {
                disabled.set(true);
                Ok(())
            }),
        )?;
        let clear = trace.clone();
        ctx.register_command(
            command_owner,
            &Command::new("clear", "Clear events", move |_| {
                clear.clear();
                Ok(())
            }),
        )?;
        ctx.register_command(
            command_owner,
            &Command::new("allow", "Allow native default", move |_| {
                cancel.set(false);
                Ok(())
            }),
        )?;
        let ordinary = StateCell::new(false);
        let form_type = ordinary.clone();
        ctx.register_command(
            command_owner,
            &Command::new("ordinary", "Remove submit behavior", move |event| {
                form_type.set(true);
                event.request_redraw();
                Ok(())
            }),
        )?;
        self.state = Some(FixtureState {
            theme,
            trace,
            wide,
            ordinary,
            applied: None,
        });
        self.prepare(ctx)?;
        Ok(())
    }
}

fn parameters() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

async fn expect(ui: &UiAutomation, expected: &Value) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot.unique_node_by_automation_id("trace").unwrap();
    let Some(AutomationValue::Text(events)) = &node.value else {
        anyhow::bail!("trace does not carry the event list")
    };
    assert_eq!(&serde_json::from_str::<Value>(events)?, expected);
    Ok(())
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = parameters();
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-render-root-browser.json"
    ))?;
    let scene = oracle["scenarios"]
        .as_array()
        .unwrap()
        .iter()
        .find(|scenario| scenario["style"] == style && scenario["mode"] == mode)
        .unwrap();
    let native = ui.find_by_id("native").await?;
    let custom = ui.find_by_id("custom").await?;
    let initial = ui.semantics_snapshot().await?;
    let hosted = initial.unique_node_by_automation_id("native").unwrap();
    let id = hosted.id;
    assert_eq!(
        f64::from(hosted.bounds.height),
        scene["initial"]["native"]["height"].as_f64().unwrap()
    );
    native.click().await?;
    expect(&ui, &scene["native"]["allow"]).await?;
    ui.invoke_command("clear").await?;
    native.focus().await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    expect(&ui, &scene["native"]["enter"]).await?;
    ui.invoke_command("clear").await?;
    ui.invoke_command("cancel").await?;
    native.click().await?;
    expect(&ui, &scene["native"]["prevent-default"]).await?;
    ui.invoke_command("wide").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let updated = ui.semantics_snapshot().await?;
    let resized = updated.unique_node_by_automation_id("native").unwrap();
    assert_eq!(resized.id, id);
    assert_eq!(
        f64::from(resized.bounds.height),
        scene["updated"]["height"].as_f64().unwrap()
    );
    ui.invoke_command("clear").await?;
    native.click().await?;
    expect(&ui, &scene["native"]["prevent-default"]).await?;
    ui.invoke_command("clear").await?;
    ui.invoke_command("allow").await?;
    ui.invoke_command("ordinary").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    native.click().await?;
    // Both callbacks survive removal of the type=submit default.
    expect(&ui, &scene["native"]["prevent-default"]).await?;
    for (gesture, key) in [("Space", NamedKey::Space), ("Enter", NamedKey::Enter)] {
        ui.invoke_command("clear").await?;
        custom.focus().await?;
        ui.press_key(Key::Named(key)).await?;
        expect(&ui, &scene["activation"]["custom"][gesture]["events"]).await?;
    }
    ui.invoke_command("clear").await?;
    custom.click().await?;
    expect(&ui, &scene["activation"]["custom"]["click"]["events"]).await?;
    ui.invoke_command("disable").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot.unique_node_by_automation_id("custom").unwrap();
    assert!(node.disabled);
    println!("Authored native Button root verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Button authored root behavior".into(),
        width: 480,
        height: 360,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-render-root").step("authored root", verify),
    );
    AppRunner::new(App { window }).run(())
}
