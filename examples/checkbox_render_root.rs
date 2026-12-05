use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    checkbox::{CheckboxProps, CheckboxRender, CheckboxRenderLink, CheckboxRenderProps},
    field::{FieldSet, GroupKind},
    form::{ButtonFormProps, ButtonType, FieldProps, Form, FormContext, FormEvents},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    time::Duration,
};

const IDS: [&str; 4] = ["native", "custom", "anchor", "default"];
const STEPS: &str = include_str!("../tests/fixtures/checkbox-render-root.json");

#[component(hierarchy:root {form {before fieldset submit_host}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    before: Rect,
    #[child]
    fieldset: FieldSet,
    #[child]
    submit_host: DynChildren,
}

#[component(hierarchy:root {target})]
struct AuthoredRoot {
    #[child]
    root: Rect,
    #[child]
    target: Rect,
}

#[derive(Clone, Default)]
struct Options {
    disabled: StateCell<bool>,
    fieldset: StateCell<bool>,
    read_only: StateCell<bool>,
    mixed: StateCell<bool>,
    cancel_click: StateCell<bool>,
    cancel_enter: StateCell<bool>,
    cancel_change: StateCell<bool>,
    disabled_submitter: StateCell<bool>,
}

impl Options {
    fn patch(&self, patch: &Value) {
        for (name, target) in [
            ("disabled", &self.disabled),
            ("fieldset", &self.fieldset),
            ("readOnly", &self.read_only),
            ("mixed", &self.mixed),
            ("cancelClick", &self.cancel_click),
            ("cancelEnter", &self.cancel_enter),
            ("cancelChange", &self.cancel_change),
            ("disabledSubmitter", &self.disabled_submitter),
        ] {
            if let Some(value) = patch[name].as_bool() {
                target.set_if_changed(value);
            }
        }
    }
}

#[derive(Clone, Default)]
struct Report {
    events: Rc<RefCell<Vec<String>>>,
    navigated: Rc<Cell<bool>>,
}

impl Report {
    fn push(&self, event: String) {
        self.events.borrow_mut().push(event);
    }
}

fn at(widget: &mut impl StyleExt, left: f32, top: f32) {
    widget
        .position(absolute())
        .inset_left(px(left))
        .inset_top(px(top));
}

fn attach_controls(
    host: &DynChildren,
    form: &FormContext,
    theme: &Theme,
    options: &Options,
    report: &Report,
) -> anyhow::Result<()> {
    for (index, id) in IDS.into_iter().enumerate() {
        let (form, theme, options, report) =
            (form.clone(), theme.clone(), options.clone(), report.clone());
        host.handle()
            .push_with::<CheckboxRender<AuthoredRoot>, _>(move |checkbox, ctx| {
                let mut state = CheckableState::default();
                state.disabled = options.disabled.clone();
                state.read_only = options.read_only.clone();
                state.value.set("yes".to_owned());
                state.unchecked_value.set(Some("no".to_owned()));
                let nav = report.navigated.clone();
                let link = CheckboxRenderLink::new("#destination", move |href, _| {
                    assert_eq!(href, "#destination");
                    nav.set(true);
                    Ok(())
                });
                let props = CheckboxRenderProps {
                    checkbox: CheckboxProps {
                        accessible_name: id,
                        indeterminate: Some(&options.mixed),
                        ..Default::default()
                    },
                    native_button: id == "native",
                    link: (id == "anchor").then_some(&link),
                    ..Default::default()
                };
                let before = checkbox.root.id();
                checkbox.configure_render(ctx, &theme, &state, props, Default::default())?;
                if id != "default" {
                    let click = report.clone();
                    let cancel = options.cancel_click.clone();
                    checkbox.root.on_activated(ctx, move |event| {
                        click.push(format!("{id}:click"));
                        if cancel.get_val() {
                            event.prevent_component_action();
                        }
                        Ok(())
                    });
                    let child = report.clone();
                    checkbox
                        .root
                        .target
                        .position(absolute())
                        .inset_left(px(4.0))
                        .inset_right(px(4.0))
                        .inset_top(px(4.0))
                        .inset_bottom(px(4.0))
                        .paint_layer(1)
                        .on_clicked(ctx, MouseButton::Left, move |_| {
                            child.push(format!("{id}:child"));
                            Ok(())
                        });
                }
                let change = report.clone();
                let canceled = options.cancel_change.clone();
                checkbox.configure_render(
                    ctx,
                    &theme,
                    &state,
                    props,
                    CheckableEvents::new(move |checked, _| {
                        change.push(format!("{id}:{checked}"));
                        Ok(if canceled.get_val() {
                            ChangeDecision::Cancel
                        } else {
                            ChangeDecision::Accept
                        })
                    }),
                )?;
                if id != "default" {
                    // Register after the second configuration as well, so cancellation is global to
                    // this key event and does not rely on the relative registration order.
                    let author = report.clone();
                    let canceled = options.cancel_enter.clone();
                    checkbox.root.on_keyboard_input(ctx, move |event, _| {
                        if canceled.get_val()
                            && event.event.logical_key == Key::Named(NamedKey::Enter)
                            && event.event.state
                                == gfx_ui_shadcn::gfx_ui::input::ElementState::Pressed
                        {
                            author.push(format!("{id}:cancel-enter"));
                            event.prevent_keyboard_activation();
                        }
                        Ok(())
                    });
                }
                assert_eq!(checkbox.id(), before);
                at(checkbox.as_mut(), 40.0 + 52.0 * index as f32, 34.0);
                checkbox.automation_id(id);
                if id != "default" {
                    form.bind(ctx, checkbox.as_ref(), FieldProps { name: Some(id) })?;
                }
                Ok(())
            })?;
    }
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        let options = Options::default();
        let report = Report::default();
        let form = self.form.context();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.form.width(pct(100.0)).height(pct(100.0));
        let submit = report.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    assert!(event.submitter().is_some());
                    assert_eq!(data.get("action"), Some("save"));
                    submit.push("submit:submitter".to_owned());
                    event.cancel();
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        self.before
            .width(px(2.0))
            .height(px(2.0))
            .automation_id("before");
        self.before.interaction_handle().set_focus_target(true);
        at(self.before.as_mut(), 12.0, 16.0);
        self.fieldset.width(pct(100.0)).height(pct(100.0));
        self.fieldset
            .configure(&theme, Some(&options.fieldset), GroupKind::Default);
        self.fieldset.content.height(pct(100.0));
        attach_controls(&self.fieldset.content, &form, &theme, &options, &report)?;

        at(self.submit_host.as_mut(), 120.0, 72.0);
        let submit_host = self.submit_host.handle();
        let availability = options.disabled_submitter.clone();
        let click = report.clone();
        submit_host.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Save",
                    disabled: Some(&availability),
                    form: ButtonFormProps {
                        button_type: ButtonType::Submit,
                        name: Some("action"),
                        value: "save",
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    click.push("submitter:click".to_owned());
                    Ok(())
                }),
            )?;
            button.automation_id("submitter");
            Ok(())
        })?;

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            let Some(patch) = step.get("patch").cloned() else {
                continue;
            };
            let name = step["name"].as_str().unwrap();
            let (options, host) = (options.clone(), submit_host.clone());
            ctx.register_command(
                self.id(),
                &Command::new(format!("patch-{name}"), "Apply test options", move |_| {
                    options.patch(&patch);
                    if patch["hideSubmitter"] == true {
                        host.clear()?;
                    }
                    Ok(())
                }),
            )?;
        }
        let report_value = State::new(String::new());
        let output = report_value.clone();
        ctx.register_command(
            self.id(),
            &Command::new("report", "Read form state", move |event| {
                let entries = form.data(&event.build_context()?)?.entries;
                output.set(
                    json!({
                        "entries": entries,
                        "events": std::mem::take(&mut *report.events.borrow_mut()),
                        "navigated": report.navigated.get(),
                    })
                    .to_string(),
                );
                Ok(())
            }),
        )?;
        self.root
            .automation_id("report")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(report_value.get_ref().clone())
            }));
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let directory = PathBuf::from(std::env::var("SHADCN_CHECKBOX_ROOT_ARTIFACTS")?);
    let idle = Duration::from_secs(4);
    ui.wait_for_id("native").visible().await?;
    let mut states = Vec::new();
    let mut bounds = Vec::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let name = step["name"].as_str().unwrap();
        if step.get("patch").is_some() {
            ui.invoke_command(format!("patch-{name}")).await?;
            ui.wait_until_idle(idle).await?;
        }
        if let Some(id) = step["focus"].as_str() {
            ui.find_by_id(id).await?.focus().await?;
        }
        if let Some(point) = step.get("click") {
            ui.click(serde_json::from_value(point.clone())?, MouseButton::Left)
                .await?;
        }
        if let Some(key) = step["key"].as_str() {
            ui.press_key(Key::Named(match key {
                "Enter" => NamedKey::Enter,
                "Space" => NamedKey::Space,
                other => anyhow::bail!("Unknown key {other}"),
            }))
            .await?;
        }
        ui.wait_until_idle(idle).await?;
        ui.invoke_command("report").await?;
        ui.wait_until_idle(idle).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut checked = Vec::new();
        let mut disabled = Vec::new();
        for id in IDS {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            assert_eq!(node.role, SemanticRole::Checkbox);
            checked.push(if node.indeterminate == Some(true) {
                "mixed"
            } else if node.checked == Some(true) {
                "true"
            } else {
                "false"
            });
            disabled.push(node.disabled);
            if name == "initial" {
                let size = node.bounds;
                bounds.push([size.x, size.y, size.width, size.height]);
            }
        }
        let focused = IDS.into_iter().chain(["before", "submitter"]).find(|id| {
            snapshot
                .unique_node_by_automation_id(id)
                .is_some_and(|node| node.focused)
        });
        let Some(AutomationValue::Text(value)) = &snapshot
            .unique_node_by_automation_id("report")
            .unwrap()
            .value
        else {
            anyhow::bail!("native report value is missing")
        };
        let report: Value = serde_json::from_str(value)?;
        states.push(json!({ "name": name, "focused": focused, "checked": checked, "disabled": disabled,
            "events": report["events"], "entries": report["entries"], "navigated": report["navigated"] }));
        if matches!(name, "initial" | "native-child" | "mixed" | "disabled-root") {
            ui.screenshot_logical((0, 0, 244, 118))
                .await?
                .save(directory.join(format!("native-{name}.png")))?;
        }
    }
    std::fs::write(
        directory.join("native.json"),
        serde_json::to_vec_pretty(&json!({ "bounds": bounds, "states": states }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Checkbox authored roots".into(),
        width: 244,
        height: 118,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("checkbox-authored-root")
            .step("Pointer, form and keyboard", capture),
    );
    AppRunner::new(App { window }).run(())
}
