//! Real-window comparison for a native Button rendered on its supplied root.
use gfx_ui_shadcn::{
    button::{
        ButtonEvents, ButtonFormProps, ButtonLayout, ButtonProps, ButtonRender, ButtonRenderLink,
        ButtonRenderProps, ButtonSize, ButtonStyle, ButtonType, ButtonVariant,
    },
    form::{Form, FormEvents, FormProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Text},
        input::{ElementState, Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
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
    hash: Rc<RefCell<String>>,
    value: State<String>,
}

impl Trace {
    fn push(&self, event: impl Into<String>) {
        self.events.borrow_mut().push(event.into());
        self.publish();
    }

    fn navigate(&self, href: &str) {
        self.hash.borrow_mut().replace_range(.., href);
        self.publish();
    }

    fn clear(&self) {
        self.events.borrow_mut().clear();
        self.hash.borrow_mut().clear();
        self.publish();
    }

    fn publish(&self) {
        self.value.set(
            serde_json::json!({ "events": &*self.events.borrow(), "hash": &*self.hash.borrow() })
                .to_string(),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cancellation {
    Allow,
    NativeDefault,
    Component,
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

#[component(hierarchy:root {form native link custom}, prepare:prepare)]
struct Fixture {
    #[child]
    root: DynChildren,
    #[child]
    form: Form,
    #[child]
    native: ButtonRender,
    #[child]
    link: ButtonRender,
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
            hash: Rc::default(),
            value: State::new(String::new()),
        };
        trace.publish();
        self.root.semantic_value(&trace.value);
        let cancel = StateCell::new(Cancellation::Allow);
        let pointer_policy = cancel.clone();
        let authored = trace.clone();
        self.native.root.on_activated(ctx, move |event| {
            authored.push("authored:native");
            match pointer_policy.get_val() {
                Cancellation::Allow => {}
                Cancellation::NativeDefault => event.prevent_default(),
                Cancellation::Component => event.prevent_component_action(),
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
        let fallback = trace.clone();
        ctx.set_activation_default(id, move |_| {
            fallback.push("authored:default");
            Ok(())
        })?;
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
        // The same veto must work on either side of the Button's registration.
        let veto = StateCell::new(None);
        let install_veto = |root: &mut DynChildren, ctx: &mut BuildContext, phase| {
            let policy = veto.clone();
            root.on_keyboard_input(ctx, move |event, _| {
                if policy.get_val() == Some(phase)
                    && event.event.logical_key == Key::Named(NamedKey::Space)
                    && event.event.state == ElementState::Released
                {
                    event.prevent_keyboard_activation();
                }
                Ok(())
            });
        };
        install_veto(&mut self.link.root, ctx, "before");
        let authored = trace.clone();
        self.link.root.on_activated(ctx, move |_| {
            authored.push("authored:link");
            Ok(())
        });
        let raw = trace.clone();
        let unavailable = disabled.clone();
        self.link.root.on_clicked(ctx, MouseButton::Left, move |_| {
            if unavailable.get_val() {
                raw.push("authored:link");
            }
            Ok(())
        });
        let readout = trace.clone();
        let link = ButtonRenderLink::new("#destination", move |href, _| {
            readout.navigate(href);
            Ok(())
        });
        let action = trace.clone();
        self.link.configure(
            ctx,
            &theme,
            ButtonRenderProps {
                button: ButtonProps {
                    disabled: Some(&disabled),
                    focusable_when_disabled: true,
                    variant: ButtonVariant::Link,
                    ..Default::default()
                },
                link: Some(&link),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                action.push("button:link");
                Ok(())
            }),
        )?;
        install_veto(&mut self.link.root, ctx, "after");
        self.link.root.automation_id("link");
        self.link.root.handle().push_with::<Text, _>(|text, _| {
            text.text("Destination".to_owned());
            Ok(())
        })?;
        let custom = trace.clone();
        self.custom.configure(
            ctx,
            &theme,
            ButtonRenderProps {
                button: ButtonProps {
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
        for (command, choice) in [
            ("cancel", Cancellation::NativeDefault),
            ("prevent-base", Cancellation::Component),
            ("allow", Cancellation::Allow),
        ] {
            let cancel = cancel.clone();
            ctx.register_command(
                command_owner,
                &Command::new(command, command, move |_| {
                    cancel.set(choice);
                    Ok(())
                }),
            )?;
        }
        for phase in ["before", "after"] {
            let veto = veto.clone();
            ctx.register_command(
                command_owner,
                &Command::new(
                    format!("cancel-link-space-{phase}"),
                    "Cancel link Space",
                    move |_| {
                        veto.set(Some(phase));
                        Ok(())
                    },
                ),
            )?;
        }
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
    let actual: Value = serde_json::from_str(events)?;
    if expected.is_array() {
        assert_eq!(&actual["events"], expected);
    } else {
        assert_eq!(&actual, expected);
    }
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
    let link = ui.find_by_id("link").await?;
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
    ui.invoke_command("prevent-base").await?;
    native.click().await?;
    expect(&ui, &scene["native"]["prevent-base"]).await?;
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
    // Removing the submitter reveals the default that the authored widget already owned.
    expect(
        &ui,
        &serde_json::json!(["authored:native", "button:native", "authored:default"]),
    )
    .await?;
    let anchor = link.snapshot().await?;
    assert_eq!(anchor.role, SemanticRole::Button);
    assert_eq!(anchor.url.as_deref(), Some("#destination"));
    assert_eq!(
        f64::from(anchor.bounds.height),
        scene["initial"]["link"]["height"].as_f64().unwrap(),
    );
    for (gesture, key) in [("Space", NamedKey::Space), ("Enter", NamedKey::Enter)] {
        ui.invoke_command("clear").await?;
        link.focus().await?;
        ui.press_key(Key::Named(key)).await?;
        expect(&ui, &scene["activation"]["link"][gesture]).await?;
    }
    ui.invoke_command("clear").await?;
    link.click().await?;
    expect(&ui, &scene["activation"]["link"]["click"]).await?;
    for phase in ["before", "after"] {
        ui.invoke_command("clear").await?;
        ui.invoke_command(format!("cancel-link-space-{phase}"))
            .await?;
        link.focus().await?;
        ui.press_key(Key::Named(NamedKey::Space)).await?;
        expect(&ui, &scene["activation"]["link"]["blockedSpace"]).await?;
    }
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
    let disabled_link = link.snapshot().await?;
    assert!(disabled_link.disabled && disabled_link.focusable);
    assert!(!disabled_link.invokable);
    native.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    assert!(link.snapshot().await?.focused);
    ui.invoke_command("clear").await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    expect(&ui, &scene["disabled"]["linkEnter"]).await?;
    ui.click(disabled_link.bounds.center().unwrap(), MouseButton::Left)
        .await?;
    expect(&ui, &scene["disabled"]["linkClick"]).await?;
    println!("Authored native Button root verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Button authored root behavior".into(),
        width: 480,
        height: 360,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_BUTTON_UIA").is_none() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("button-render-root").step("authored root", verify),
        );
    }
    AppRunner::new(App { window }).run(())
}
