//! Compare retained Switch default actions with trusted Chromium interactions.
use gfx_ui_shadcn::{
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    field::{FieldSet, GroupKind},
    form::{ButtonFormProps, ButtonType, FieldProps, Form, FormEvents},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationNode, AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
    input::{Input, InputProps, InputState},
    style::Style,
    switch::{SwitchProps, SwitchRender, SwitchRenderLink, SwitchRenderProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

const SIZE: (u32, u32) = (230, 110);
const CONTROLS: [&str; 4] = ["anchor", "submit", "reset", "custom"];

#[component(hierarchy:root {form {editor fieldset}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    editor: Input,
    #[child]
    fieldset: FieldSet,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Cancellation {
    #[default]
    None,
    Default,
    Component,
    Both,
    Proposal,
}

#[derive(Clone, Default)]
struct Options {
    cancellation: StateCell<Cancellation>,
    disabled: StateCell<bool>,
    fieldset: StateCell<bool>,
    read_only: StateCell<bool>,
}

#[derive(Clone, Default)]
struct Trace {
    events: Rc<RefCell<Vec<Value>>>,
    destination: State<Option<String>>,
}
impl Trace {
    fn log(&self, value: impl Into<Value>) {
        self.events.borrow_mut().push(value.into());
    }
}

fn appearance() -> (&'static str, &'static str, Theme) {
    let (style, style_name) = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        (Style::Vega, "vega")
    } else {
        (Style::Nova, "nova")
    };
    let (mode, mode_name) = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        (Mode::Dark, "dark")
    } else {
        (Mode::Light, "light")
    };
    (style_name, mode_name, Theme::new(mode, style))
}

fn at(widget: &mut impl StyleExt, left: f32, top: f32) {
    widget
        .position(absolute())
        .inset_left(px(left))
        .inset_top(px(top));
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        let trace = Trace::default();
        let options = Options::default();
        let form = self.form.context();
        let editor = InputState::new("seed");
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.form.width(pct(100.)).height(pct(100.));
        let submit_log = trace.clone();
        let reset_log = trace.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    assert!(event.submitter().is_some());
                    submit_log.log(json!(data.entries));
                    event.cancel();
                    Ok(())
                })),
                on_reset: Some(Rc::new(move |_| {
                    reset_log.log("form:reset");
                    Ok(())
                })),
            },
        )?;
        self.editor.configure(
            ctx,
            &theme,
            &editor,
            InputProps {
                accessible_name: "Editor",
                ..Default::default()
            },
            Default::default(),
        )?;
        self.editor
            .automation_id("editor")
            .width(px(30.))
            .height(px(12.));
        at(self.editor.as_mut(), 8., 3.);
        form.bind(
            ctx,
            self.editor.as_ref(),
            FieldProps {
                name: Some("editor"),
            },
        )?;
        self.fieldset.width(pct(100.)).height(pct(100.));
        self.fieldset
            .configure(&theme, Some(&options.fieldset), GroupKind::Default);
        self.fieldset.content.height(pct(100.));
        for (id, x, kind) in [
            ("anchor", 20., ButtonType::Button),
            ("submit", 70., ButtonType::Submit),
            ("reset", 120., ButtonType::Reset),
            ("custom", 170., ButtonType::Button),
        ] {
            let (theme, form, trace, options) =
                (theme.clone(), form.clone(), trace.clone(), options.clone());
            self.fieldset
                .content
                .handle()
                .push_with::<SwitchRender<Rect>, _>(move |render, ctx| {
                    let destination = trace.destination.clone();
                    let anchor = SwitchRenderLink::new("#destination", move |href, _| {
                        destination.set(Some(href.to_owned()));
                        Ok(())
                    });
                    let mut state = CheckableState::new(false);
                    state.disabled = options.disabled.clone();
                    state.read_only = options.read_only.clone();
                    state.value.set("yes".into());
                    state.unchecked_value.set(Some("no".into()));
                    let change_trace = trace.clone();
                    let cancellation = options.cancellation.clone();
                    render.configure_render(
                        ctx,
                        &theme,
                        &state,
                        SwitchRenderProps {
                            switch: SwitchProps {
                                accessible_name: id,
                                ..Default::default()
                            },
                            native_button: kind != ButtonType::Button,
                            form: ButtonFormProps {
                                button_type: kind,
                                name: Some("action"),
                                value: id,
                                ..Default::default()
                            },
                            link: (id == "anchor").then_some(&anchor),
                            ..Default::default()
                        },
                        CheckableEvents::new(move |checked, _| {
                            change_trace.log(format!("{id}:{checked}"));
                            Ok(if cancellation.get_val() == Cancellation::Proposal {
                                ChangeDecision::Cancel
                            } else {
                                ChangeDecision::Accept
                            })
                        }),
                    )?;
                    // The authored handler is added AFTER configuration. The renderer's component
                    // phase still observes its cancellation and runs after its log entry.
                    render.root.on_activated(ctx, move |event| {
                        trace.log(format!("{id}:click"));
                        let cancellation = options.cancellation.get_val();
                        if matches!(cancellation, Cancellation::Default | Cancellation::Both) {
                            event.prevent_default();
                        }
                        if matches!(cancellation, Cancellation::Component | Cancellation::Both) {
                            event.prevent_component_action();
                        }
                        Ok(())
                    });
                    at(render.as_mut(), x, 43.);
                    render.automation_id(id);
                    render.thumb.automation_id(format!("{id}-thumb"));
                    form.bind(ctx, render.as_ref(), FieldProps { name: Some(id) })?;
                    Ok(())
                })?;
        }

        let owner = self.id();
        for (id, source, value) in [
            ("readonly", &options.read_only, true),
            ("fieldset", &options.fieldset, true),
            ("unfieldset", &options.fieldset, false),
            ("disable", &options.disabled, true),
        ] {
            let source = source.clone();
            ctx.register_command(
                owner,
                &Command::new(id, id, move |_| {
                    source.set(value);
                    Ok(())
                }),
            )?;
        }
        for (id, value) in [
            ("allow", Cancellation::None),
            ("cancel-default", Cancellation::Default),
            ("cancel-component", Cancellation::Component),
            ("cancel-both", Cancellation::Both),
            ("cancel-change", Cancellation::Proposal),
        ] {
            let cancellation = options.cancellation.clone();
            ctx.register_command(
                owner,
                &Command::new(id, id, move |_| {
                    cancellation.set(value);
                    Ok(())
                }),
            )?;
        }
        ctx.register_command(
            owner,
            &Command::new("edit", "Edit", move |_| {
                editor.value.set("edited".into());
                Ok(())
            }),
        )?;
        ctx.register_command(
            owner,
            &Command::new("blur-editor", "Blur editor", move |event| {
                event.request_clear_focus();
                Ok(())
            }),
        )?;
        let reset = trace.clone();
        ctx.register_command(
            owner,
            &Command::new("clear", "Clear log", move |_| {
                reset.events.borrow_mut().clear();
                reset.destination.set(None);
                Ok(())
            }),
        )?;
        let data = State::new(String::new());
        let output = data.clone();
        ctx.register_command(
            owner,
            &Command::new("report", "Report", move |event| {
                let entries = form.data(&event.build_context()?)?.entries;
                output.set(
                    json!({
                        "entries": entries, "events": &*trace.events.borrow(),
                        "destination": &*trace.destination.get_ref(),
                    })
                    .to_string(),
                );
                Ok(())
            }),
        )?;
        self.root
            .automation_id("data")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(data.get_ref().clone())
            }));
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn bounds(node: &AutomationNode) -> [f32; 4] {
    let b = node.bounds;
    [b.x, b.y, b.width, b.height]
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let directory = std::env::var_os("SHADCN_SWITCH_DEFAULTS_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/switch-authored-defaults".into());
    std::fs::create_dir_all(&directory)?;
    ui.wait_for_id("anchor").visible().await?;
    let press = |id, key| {
        let ui = ui.clone();
        async move {
            ui.find_by_id(id).await?.focus().await?;
            ui.press_key(Key::Named(key)).await?;
            Ok::<(), anyhow::Error>(())
        }
    };
    let click = |id| {
        let ui = ui.clone();
        async move {
            ui.find_by_id(id)
                .await?
                .click()
                .await
                .map_err(anyhow::Error::new)
        }
    };
    let mut states = Vec::new();
    let mut identities = None;
    for phase in [
        "initial",
        "anchor-click",
        "anchor-enter",
        "anchor-space",
        "anchor-cancel-default",
        "anchor-cancel-component",
        "anchor-cancel-both",
        "anchor-cancel-change",
        "custom-enter",
        "custom-space",
        "submit-click",
        "submit-implicit",
        "submit-cancel-component",
        "reset-click",
        "readonly-anchor-space",
        "readonly-anchor-enter",
        "readonly-submit",
        "readonly-implicit",
        "readonly-cancel-default",
        "readonly-reset",
        "fieldset-anchor",
        "fieldset-implicit",
        "disabled-anchor",
        "disabled-implicit",
    ] {
        ui.invoke_command("clear").await?;
        match phase {
            "anchor-click" => click("anchor").await?,
            "anchor-enter" | "readonly-anchor-enter" => press("anchor", NamedKey::Enter).await?,
            "anchor-space" => press("anchor", NamedKey::Space).await?,
            "anchor-cancel-default" => {
                ui.invoke_command("cancel-default").await?;
                click("anchor").await?;
            }
            "anchor-cancel-component" => {
                ui.invoke_command("cancel-component").await?;
                press("anchor", NamedKey::Enter).await?;
            }
            "anchor-cancel-both" => {
                ui.invoke_command("cancel-both").await?;
                click("anchor").await?;
            }
            "anchor-cancel-change" => {
                ui.invoke_command("cancel-change").await?;
                click("anchor").await?;
            }
            "custom-enter" => {
                ui.invoke_command("allow").await?;
                press("custom", NamedKey::Enter).await?;
            }
            "custom-space" => press("custom", NamedKey::Space).await?,
            "submit-click" => click("submit").await?,
            "submit-implicit" | "readonly-implicit" | "fieldset-implicit" | "disabled-implicit" => {
                press("editor", NamedKey::Enter).await?;
                // The editor's continuous caret blink counts as a native frame source.
                // Blur after the implicit action so the Switch can reach its settled sample.
                ui.invoke_command("blur-editor").await?;
            }
            "submit-cancel-component" => {
                ui.invoke_command("cancel-component").await?;
                press("submit", NamedKey::Space).await?;
            }
            "reset-click" => {
                ui.invoke_command("allow").await?;
                ui.invoke_command("edit").await?;
                click("reset").await?;
            }
            "readonly-anchor-space" => {
                ui.invoke_command("readonly").await?;
                press("anchor", NamedKey::Space).await?;
            }
            "readonly-submit" => press("submit", NamedKey::Enter).await?,
            "readonly-cancel-default" => {
                ui.invoke_command("cancel-default").await?;
                click("submit").await?;
            }
            "readonly-reset" => {
                ui.invoke_command("allow").await?;
                press("reset", NamedKey::Space).await?;
            }
            "fieldset-anchor" => {
                ui.invoke_command("fieldset").await?;
                press("anchor", NamedKey::Enter).await?;
            }
            "disabled-anchor" => {
                ui.invoke_command("unfieldset").await?;
                ui.invoke_command("disable").await?;
                press("anchor", NamedKey::Enter).await?;
            }
            _ => {}
        }
        ui.move_mouse((218., 96.)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("report").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let node = |id: &str| {
            snapshot
                .unique_node_by_automation_id(id)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Missing {id} during {phase}"))
        };
        let Some(AutomationValue::Text(data)) = node("data")?.value else {
            anyhow::bail!("Missing form readout during {phase}");
        };
        let mut state: Value = serde_json::from_str(&data)?;
        state["phase"] = json!(phase);
        let mut current_ids = Vec::new();
        for id in CONTROLS {
            let root = node(id)?;
            let thumb = node(&format!("{id}-thumb"))?;
            assert_eq!(root.role, SemanticRole::Switch);
            assert_eq!(root.name.as_deref(), Some(id));
            if id == "anchor" {
                assert_eq!(root.url.as_deref(), Some("#destination"));
            }
            current_ids.extend([root.id, thumb.id]);
            state["controls"][id] = json!({
                "checked": root.checked, "box": bounds(&root), "thumb": bounds(&thumb),
            });
        }
        assert_eq!(
            identities.get_or_insert_with(|| current_ids.clone()),
            &current_ids
        );
        states.push(state);
        if matches!(
            phase,
            "anchor-enter" | "custom-space" | "readonly-submit" | "disabled-anchor"
        ) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(directory.join(format!("native-{style}-{mode}-{phase}.png")))?;
        }
    }
    let file = directory.join(format!("native-{style}-{mode}.json"));
    std::fs::write(
        file,
        serde_json::to_vec_pretty(&json!({"style":style,"mode":mode,"states":states}))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let w = Window::new(WindowConfig {
        title: "Switch authored default actions".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("switch-authored-defaults")
            .step("Switch and platform defaults", capture),
    );
    AppRunner::new(Demo { window: w }).run(())
}
