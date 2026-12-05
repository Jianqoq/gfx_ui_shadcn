//! Record native Base checkbox-group field transactions with real DX12 input and presentation.
use gfx_ui_shadcn::{
    button::{Button, ButtonFormProps, ButtonProps, ButtonType},
    checkable::{CheckableContext, CheckableState},
    checkbox::{
        Checkbox, CheckboxGroup, CheckboxGroupFieldOptions, CheckboxGroupFieldState,
        CheckboxGroupMember, CheckboxGroupState, CheckboxProps, CheckboxRenderProps,
    },
    field::{Field, FieldError},
    form::{FieldProps as FormFieldProps, Form, FormEvents, ValidationMode},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

const IDS: [&str; 4] = ["parent", "a", "b", "c"];
const STEPS: &str = include_str!("../tests/fixtures/checkbox-field-validation.json");
const SIZE: (u32, u32) = (304, 162);
const CAPTURES: [&str; 5] = [
    "initial",
    "submit-empty",
    "server-errors",
    "custom-validity",
    "disable-invalid-field",
];

#[component(hierarchy:root {form {field {group error} submit outside}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    field: Field,
    #[child]
    group: CheckboxGroup,
    #[child]
    error: FieldError,
    #[child]
    submit: Button,
    #[child]
    outside: Button,
}

fn at(widget: &mut impl StyleExt, x: f32, y: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y));
}

fn mode() -> ValidationMode {
    match std::env::var("SHADCN_FIELD_VALIDATION").as_deref() {
        Ok("onBlur") => ValidationMode::OnBlur,
        Ok("onChange") => ValidationMode::OnChange,
        _ => ValidationMode::OnSubmit,
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.form.width(pct(100.)).height(pct(100.));
        let form = self.form.context();
        let submission = Rc::new(RefCell::new(Vec::new()));
        let submitted = submission.clone();
        let pending_entries = State::new(Vec::<(String, String)>::new());
        let entries = pending_entries.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    let values = event.field_values();
                    let logical = values
                        .get::<Vec<String>>("alerts")
                        .map_or_else(|| json!({}), |value| json!({"alerts": value}));
                    entries.set(data.entries.clone());
                    submitted.borrow_mut().push(logical);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        self.field
            .configure(&theme, &Default::default(), Default::default());
        at(self.field.as_mut(), 20., 16.);
        self.field.width(px(264.)).height(px(100.));

        let field_state = CheckboxGroupFieldState::default();
        let state = CheckboxGroupState::default();
        state
            .all_values
            .set(Some(["a", "b", "c"].map(str::to_owned).to_vec()));
        let blocked = StateCell::new(false);
        let gate = blocked.clone();
        let validation = Rc::new(RefCell::new(Vec::new()));
        let calls = validation.clone();
        self.group.configure_validated(
            ctx,
            &state,
            "",
            Default::default(),
            CheckboxGroupFieldOptions {
                form: &form,
                name: "alerts",
                state: &field_state,
                mode: mode(),
                validate: Some(Rc::new(move |value, values| {
                    let logical = values
                        .get::<Vec<String>>("alerts")
                        .map_or_else(|| json!({}), |value| json!({"alerts": value}));
                    calls.borrow_mut().push(json!([value, logical]));
                    if gate.get_val() {
                        Some(
                            ["Review alert settings", "Confirm this delivery channel"]
                                .map(str::to_owned)
                                .to_vec(),
                        )
                    } else if value.iter().any(|v| v == "a") && value.iter().any(|v| v == "b") {
                        None
                    } else {
                        Some(vec!["Select both alerts".into()])
                    }
                })),
            },
        )?;
        at(self.group.as_mut(), 8., 4.);
        self.group.width(px(160.)).height(px(16.));

        let field = self.group.field_context();
        field.configure_error(ctx, &theme, &mut self.error)?;
        at(self.error.as_mut(), 8., 36.);
        self.error.width(px(250.)).automation_id("error");

        let contexts = Rc::new(RefCell::new(Vec::<(&'static str, CheckableContext)>::new()));
        for (index, id) in IDS.into_iter().enumerate() {
            let (group, theme, form, contexts) = (
                self.group.context(),
                theme.clone(),
                form.clone(),
                contexts.clone(),
            );
            self.group
                .handle()
                .push_with::<Checkbox, _>(move |checkbox, ctx| {
                    let input = CheckableState::default();
                    input.value.set(id.to_owned());
                    input.required.set(id != "parent");
                    input.disabled.set(id == "c");
                    checkbox.configure_grouped(
                        ctx,
                        &theme,
                        &input,
                        CheckboxRenderProps {
                            checkbox: CheckboxProps {
                                accessible_name: id,
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        if id == "parent" {
                            CheckboxGroupMember::Parent(&group)
                        } else {
                            CheckboxGroupMember::Item(&group)
                        },
                        Default::default(),
                    )?;
                    checkbox.automation_id(id);
                    at(checkbox.as_mut(), index as f32 * 36., 0.);
                    form.bind(
                        ctx,
                        checkbox.as_ref(),
                        FormFieldProps {
                            name: Some("ignored-name"),
                        },
                    )?;
                    contexts.borrow_mut().push((id, checkbox.context()));
                    Ok(())
                })?;
        }

        self.submit.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Submit",
                form: ButtonFormProps {
                    button_type: ButtonType::Submit,
                    ..Default::default()
                },
                ..Default::default()
            },
            Default::default(),
        )?;
        at(self.submit.as_mut(), 28., 118.);
        self.submit.automation_id("submit");
        self.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Outside",
                ..Default::default()
            },
            Default::default(),
        )?;
        at(self.outside.as_mut(), 100., 118.);
        self.outside.automation_id("outside");

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            if let Some(patch) = step.get("patch").cloned() {
                let command = format!("patch-{}", step["phase"].as_str().unwrap());
                let (blocked, field_state, field) =
                    (blocked.clone(), field_state.clone(), field.clone());
                ctx.register_command(
                    self.id(),
                    &Command::new(command, "Update Field inputs", move |event| {
                        if let Some(disabled) = patch["disabled"].as_bool() {
                            field_state.disabled.set_if_changed(disabled);
                        }
                        if let Some(blocked_value) = patch["blocked"].as_bool() {
                            blocked.set_if_changed(blocked_value);
                        }
                        if let Some(errors) = patch["errors"].get("alerts") {
                            field.apply_errors(event, serde_json::from_value(errors.clone())?)?;
                        }
                        Ok(())
                    }),
                )?;
            }
        }
        let target = field.clone();
        ctx.register_command(
            self.id(),
            &Command::new("validate", "Validate the Field", move |event| {
                target.validate(&event.build_context()?)
            }),
        )?;
        let output = State::new(String::new());
        let report = output.clone();
        ctx.register_command(self.id(), &Command::new("report", "Read field and native inputs", move |event| {
            let current_ctx = event.build_context()?;
            let data = form.data(&current_ctx)?;
            let submissions = std::mem::take(&mut *submission.borrow_mut());
            if !submissions.is_empty() {
                assert_eq!(*pending_entries.get_ref(), data.entries);
            }
            let inputs: Vec<_> = contexts.borrow().iter().map(|(id, context)| {
                let input = context.form_snapshot(Some("ignored-name"))?;
                Ok(json!({
                    "id": id, "checked": input.checked, "disabled": input.input_disabled,
                    "required": input.required, "valueMissing": input.value_missing,
                    "customError": input.custom_validity.is_some(), "valid": input.valid, "name": input.name.unwrap_or_default(),
                }))
            }).collect::<anyhow::Result<_>>()?;
            let state = field.status.get_val();
            let messages: Vec<_> = field.errors.errors.get_ref().iter().filter_map(Option::as_deref).map(str::to_owned).collect();
            let text = match messages.as_slice() {
                [] => None,
                [only] => Some(only.clone()),
                _ => Some(messages.concat()),
            };
            report.set(json!({
                "entries": data.entries, "inputs": inputs,
                "validation": std::mem::take(&mut *validation.borrow_mut()),
                "submits": submissions,
                "field": {"disabled": state.disabled, "valid": state.valid == Some(true),
                    "invalid": state.valid == Some(false), "dirty": state.dirty, "touched": state.touched,
                    "filled": state.filled, "focused": state.focused},
                "error": if messages.len() > 1 { messages } else { Vec::new() },
                "errorText": text,
            }).to_string());
            Ok(())
        }))?;
        self.root
            .automation_id("report")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(output.get_ref().clone())
            }));
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let directory = PathBuf::from(std::env::var_os("SHADCN_FIELD_ARTIFACTS").unwrap());
    let idle = Duration::from_secs(4);
    ui.wait_for_id("a").visible().await?;
    let mut states = Vec::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().unwrap();
        if step.get("patch").is_some() {
            ui.invoke_command(format!("patch-{phase}")).await?;
            ui.wait_until_idle(idle).await?;
        }
        if let Some(click) = step["click"].as_str() {
            let bounds = ui
                .semantics_snapshot()
                .await?
                .unique_node_by_automation_id(click)
                .unwrap()
                .bounds;
            ui.click(
                (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
                MouseButton::Left,
            )
            .await?;
        }
        if step["validate"] == true {
            ui.invoke_command("validate").await?;
        }
        ui.wait_until_idle(idle).await?;
        ui.invoke_command("report").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(data)) = &snapshot
            .unique_node_by_automation_id("report")
            .unwrap()
            .value
        else {
            anyhow::bail!("Native validation report is missing");
        };
        let mut report: Value = serde_json::from_str(data)?;
        let focused = IDS.into_iter().chain(["submit", "outside"]).find(|id| {
            snapshot
                .unique_node_by_automation_id(id)
                .is_some_and(|node| node.focused)
        });
        report["focus"] = json!(focused);
        report["phase"] = json!(phase);
        let error = snapshot
            .unique_node_by_automation_id("error")
            .filter(|error| error.visible);
        assert_eq!(error.is_some(), !report["errorText"].is_null());
        for (input, id) in report["inputs"].as_array_mut().unwrap().iter_mut().zip(IDS) {
            assert_eq!(input["id"], id);
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            input["ariaChecked"] = json!(if node.indeterminate == Some(true) {
                "mixed"
            } else if node.checked == Some(true) {
                "true"
            } else {
                "false"
            });
            input["ariaInvalid"] = json!(node.invalid == Some(true));
            let bounds = node.bounds;
            input["bounds"] = json!([bounds.x, bounds.y, bounds.width, bounds.height]);
            input["describesError"] =
                json!(error.is_some_and(|error| node.described_by.contains(&error.id)));
        }
        if CAPTURES.contains(&phase) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(directory.join(format!("native-{phase}.png")))?;
        }
        states.push(report);
    }
    std::fs::write(
        directory.join("native.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Checkbox Field validation".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("checkbox-field-validation")
            .step("check, blur and submit", capture),
    );
    AppRunner::new(App { window }).run(())
}
