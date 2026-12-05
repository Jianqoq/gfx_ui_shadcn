//! Real DX12 acceptance for debounced and out-of-order Checkbox group validation.
use gfx_ui_shadcn::{
    button::{Button, ButtonFormProps, ButtonProps, ButtonType},
    checkable::{CheckableContext, CheckableState},
    checkbox::{
        Checkbox, CheckboxGroup, CheckboxGroupAsyncValidator, CheckboxGroupFieldOptions,
        CheckboxGroupFieldState, CheckboxGroupMember, CheckboxGroupState,
        CheckboxGroupValidationCompletion, CheckboxGroupValidationPolicy, CheckboxProps,
        CheckboxRenderProps,
    },
    field::FieldError,
    form::{FieldProps, Form, FormEvents, ValidationMode},
    gfx_ui::{
        Command,
        app::{App, AppRunner, AppVisitor, EventLoopHandle, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        lib::tokio::{sync::oneshot, time::sleep},
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        utils::async_executor::AsyncExecutor,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc, time::Duration};

const STEPS: &str = include_str!("../tests/fixtures/checkbox-async-validation.json");
const IDS: [&str; 2] = ["a", "b"];
const SIZE: (u32, u32) = (260, 130);
const DEBOUNCE: Duration = Duration::from_millis(900);

#[component(hierarchy:root {form {group error submit}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    group: CheckboxGroup,
    #[child]
    error: FieldError,
    #[child]
    submit: Button,
}

type Reply = oneshot::Sender<Option<Vec<String>>>;
#[derive(Default)]
struct Trace {
    calls: RefCell<Vec<Vec<String>>>,
    submissions: RefCell<Vec<Value>>,
    pending: RefCell<HashMap<usize, Reply>>,
    inputs: RefCell<Vec<(&'static str, CheckableContext)>>,
}

fn at(widget: &mut impl StyleExt, x: f32, y: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y));
}

impl WidgetInit for Scene {
    type Args<'a> = &'a AsyncExecutor;

    fn init(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        executor: &AsyncExecutor,
    ) -> anyhow::Result<()> {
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
        // Match the browser fixture's disabled CSS transitions for these resting paint captures.
        theme
            .motion
            .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.form.width(pct(100.)).height(pct(100.));
        let form = self.form.context();
        let trace = Rc::new(Trace::default());
        let submitted = trace.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |_, event| {
                    let values = event.field_values().get::<Vec<String>>("alerts").unwrap();
                    submitted
                        .submissions
                        .borrow_mut()
                        .push(json!({"alerts": values}));
                    Ok(())
                })),
                ..Default::default()
            },
        )?;

        let calls = trace.clone();
        let validator = CheckboxGroupAsyncValidator::new(executor, move |selected, values, _| {
            assert_eq!(selected, values.get::<Vec<String>>("alerts").unwrap());
            let mut history = calls.calls.borrow_mut();
            history.push(selected.to_vec());
            let (sender, receiver) = oneshot::channel();
            calls.pending.borrow_mut().insert(history.len(), sender);
            async move { Ok(receiver.await?) }
        });
        self.group.configure_validated(
            ctx,
            &CheckboxGroupState::default(),
            "Alerts",
            Default::default(),
            CheckboxGroupFieldOptions {
                form: &form,
                name: "alerts",
                state: &CheckboxGroupFieldState::default(),
                mode: ValidationMode::OnChange,
                validate: None,
            }
            .with_validation(CheckboxGroupValidationPolicy {
                debounce: DEBOUNCE,
                asynchronous: Some(validator),
            }),
        )?;
        at(self.group.as_mut(), 20., 16.);
        self.group
            .width(px(230.))
            .height(px(74.))
            .automation_id("field");

        for (index, id) in IDS.into_iter().enumerate() {
            let (group, theme, form, trace) = (
                self.group.context(),
                theme.clone(),
                form.clone(),
                trace.clone(),
            );
            self.group
                .handle()
                .push_with::<Checkbox, _>(move |checkbox, ctx| {
                    let state = CheckableState::default();
                    state.required.set(id == "a");
                    state.value.set(id.into());
                    checkbox.configure_grouped(
                        ctx,
                        &theme,
                        &state,
                        CheckboxRenderProps {
                            checkbox: CheckboxProps {
                                accessible_name: if id == "a" { "A" } else { "B" },
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        CheckboxGroupMember::Item(&group),
                        Default::default(),
                    )?;
                    checkbox.automation_id(id);
                    at(checkbox.as_mut(), 8. + 36. * index as f32, 4.);
                    form.bind(ctx, checkbox.as_ref(), FieldProps::default())?;
                    trace.inputs.borrow_mut().push((id, checkbox.context()));
                    Ok(())
                })?;
        }

        let field = self.group.field_context();
        field.configure_error(ctx, &theme, &mut self.error)?;
        at(self.error.as_mut(), 28., 49.);
        self.error.width(px(210.)).automation_id("error");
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
        self.submit.automation_id("submit");
        at(self.submit.as_mut(), 28., 86.);

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            if let Some(resolve) = step["resolve"].as_array() {
                let id = resolve[0].as_u64().unwrap() as usize;
                let result = resolve[1].as_str().map(|message| vec![message.to_owned()]);
                let trace = trace.clone();
                ctx.register_command(
                    self.id(),
                    &Command::new(format!("resolve-{id}"), "Complete validator", move |_| {
                        let sender =
                            trace.pending.borrow_mut().remove(&id).ok_or_else(|| {
                                anyhow::anyhow!("Unknown validation request {id}")
                            })?;
                        // The resource may already have dropped a superseded future.
                        let _ = sender.send(result.clone());
                        Ok(())
                    }),
                )?;
            }
        }

        let output = State::new(String::new());
        let snapshot = output.clone();
        ctx.register_command(self.id(), &Command::new("report", "Read validation state", move |event| {
            let entries = form.data(&event.build_context()?)?.entries;
            let status = field.status.get_val();
            let error = field.errors.errors.get_ref().iter().find_map(Clone::clone);
            let items = trace.inputs.borrow().iter().map(|(id, input)| {
                let value = input.form_snapshot(None)?;
                Ok(json!({"id": id, "checked": if value.checked { "true" } else { "false" },
                    "missing": value.value_missing, "customError": value.custom_validity.is_some()}))
            }).collect::<anyhow::Result<Vec<_>>>()?;
            snapshot.set(json!({
                "calls": *trace.calls.borrow(), "submissions": *trace.submissions.borrow(), "entries": entries,
                "valid": status.valid == Some(true), "invalid": status.valid == Some(false), "error": error,
                "items": items,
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
    let output = PathBuf::from(std::env::var_os("SHADCN_ASYNC_CHECKBOX_ARTIFACTS").unwrap());
    ui.wait_for_id("a").visible().await?;
    let mut states = Vec::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().unwrap();
        if let Some(id) = step["click"].as_str() {
            let bounds = ui
                .semantics_snapshot()
                .await?
                .unique_node_by_automation_id(id)
                .unwrap()
                .bounds;
            ui.click(
                (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
                MouseButton::Left,
            )
            .await?;
        }
        if let Some(id) = step["resolve"][0].as_u64() {
            ui.invoke_command(format!("resolve-{id}")).await?;
            match id {
                1 => {
                    ui.wait_for_id("error").visible().await?;
                }
                4 => {
                    ui.wait_for_id_absent("error").await?;
                }
                _ => {
                    sleep(Duration::from_millis(60)).await;
                }
            }
        }
        if matches!(step["requests"].as_u64(), Some(2 | 3)) {
            ui.wait_until_idle(Duration::from_secs(5)).await?;
        }
        if step["settleDelay"] == true {
            sleep(DEBOUNCE + Duration::from_millis(80)).await;
            ui.wait_until_idle(Duration::from_secs(5)).await?;
        }
        ui.invoke_command("report").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(data)) = &snapshot
            .unique_node_by_automation_id("report")
            .unwrap()
            .value
        else {
            anyhow::bail!("Native validation report is missing");
        };
        let mut state: Value = serde_json::from_str(data)?;
        if let Some(requests) = step["requests"].as_u64() {
            assert_eq!(
                state["calls"].as_array().unwrap().len(),
                requests as usize,
                "{phase}"
            );
        }
        let focused = IDS.into_iter().chain(["submit"]).find(|id| {
            snapshot
                .unique_node_by_automation_id(id)
                .is_some_and(|node| node.focused)
        });
        state["focus"] = json!(focused);
        state["phase"] = json!(phase);
        let error = snapshot
            .unique_node_by_automation_id("error")
            .filter(|node| node.visible);
        for (item, id) in state["items"].as_array_mut().unwrap().iter_mut().zip(IDS) {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            item["invalid"] = json!(node.invalid == Some(true));
            item["describes"] =
                json!(error.is_some_and(|error| node.described_by.contains(&error.id)));
            let bounds = node.bounds;
            item["bounds"] = json!([bounds.x, bounds.y, bounds.width, bounds.height]);
        }
        if matches!(
            phase,
            "settle-missing" | "ignore-old-result-during-delay" | "newest-success-clears-error"
        ) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(output.join(format!("native-{phase}.png")))?;
        }
        states.push(state);
    }
    std::fs::write(
        output.join("native.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

struct Demo {
    window: Window<Scene>,
}

impl App for Demo {
    type Args<'a> = ();

    fn init(
        &mut self,
        event_loop: &EventLoopHandle,
        executor: &AsyncExecutor,
        _: (),
    ) -> anyhow::Result<()> {
        self.window.init(event_loop, executor, executor)
    }

    fn visit<V: AppVisitor>(&mut self, visitor: &mut V) -> anyhow::Result<()> {
        visitor.visit(&mut self.window)?;
        Ok(())
    }
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Async Checkbox field".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("async-checkbox-validation").step("Debounce and complete", capture),
    );
    AppRunner::new(Demo { window })
        .on_message::<CheckboxGroupValidationCompletion>(|message, app, _| {
            if app
                .window
                .get_widget_mut()
                .is_some_and(|root| root.group.field_context().apply_validation(message))
            {
                app.window.request_redraw();
            }
            Ok(())
        })
        .run(())
}
