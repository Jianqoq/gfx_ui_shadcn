//! Compare live CheckboxGroup interaction and native Form entries with pinned Base UI.
use gfx_ui_shadcn::{
    checkable::{ChangeDecision, CheckableContext, CheckableEvents, CheckableState},
    checkbox::{
        Checkbox, CheckboxGroup, CheckboxGroupEvents, CheckboxGroupMember, CheckboxGroupState,
        CheckboxProps, CheckboxRenderProps,
    },
    field::FieldItem,
    form::{FieldProps, Form, FormContext},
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
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell, batch},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

const IDS: [&str; 6] = ["parent", "alpha", "beta", "gamma", "one", "two"];
const CAPTURES: [&str; 5] = [
    "initial",
    "select-all",
    "clear-except-disabled",
    "disable-group",
    "enable-item",
];
const STEPS: &str = include_str!("../tests/fixtures/checkbox-group.json");

#[component(hierarchy:root {form {whole plain}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    whole: CheckboxGroup,
    #[child]
    plain: CheckboxGroup,
}

#[component(hierarchy:item {checkbox})]
struct ScopedCheckbox {
    #[child]
    item: FieldItem,
    #[child]
    checkbox: Checkbox,
}

#[derive(Clone, Default)]
struct Gates {
    disabled: StateCell<bool>,
    item_disabled: StateCell<bool>,
    cancel_item: StateCell<bool>,
    cancel_group: StateCell<bool>,
    accept_plain: StateCell<bool>,
}

impl Gates {
    fn patch(&self, patch: &Value, plain: &State<Vec<String>>) -> anyhow::Result<()> {
        batch(|| {
            for (key, gate) in [
                ("disabled", &self.disabled),
                ("itemDisabled", &self.item_disabled),
                ("cancelItem", &self.cancel_item),
                ("cancelGroup", &self.cancel_group),
                ("acceptPlain", &self.accept_plain),
            ] {
                if let Some(value) = patch[key].as_bool() {
                    gate.set_if_changed(value);
                }
            }
            if let Some(value) = patch.get("plainValue") {
                plain.set_if_changed(serde_json::from_value(value.clone())?);
            }
            Ok(())
        })
    }
}

#[derive(Clone, Default)]
struct Report {
    events: Rc<RefCell<Vec<Value>>>,
    inputs: Rc<RefCell<Vec<(&'static str, CheckableContext)>>>,
}

impl Report {
    fn events(&self) -> Vec<Value> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
    fn inputs(&self) -> anyhow::Result<Vec<Value>> {
        self.inputs
            .borrow()
            .iter()
            .map(|(id, control)| {
                let input = control.form_snapshot(None)?;
                Ok(json!({
                    "id": id, "inputChecked": input.checked, "inputMixed": input.indeterminate,
                    "inputDisabled": input.input_disabled, "value": input.value,
                }))
            })
            .collect()
    }
}

fn keys(values: &[&str]) -> Vec<String> {
    values.iter().map(|key| (*key).to_owned()).collect()
}

fn at(widget: &mut impl StyleExt, x: f32, y: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y));
}

fn attach_members(
    group: &CheckboxGroup,
    ids: &[&'static str],
    form: &FormContext,
    theme: &Theme,
    gates: &Gates,
    report: &Report,
) -> anyhow::Result<()> {
    for (index, &id) in ids.iter().enumerate() {
        let group_context = group.context();
        let (form, theme, gates, report) =
            (form.clone(), theme.clone(), gates.clone(), report.clone());
        group
            .handle()
            .push_with::<ScopedCheckbox, _>(move |definition, ctx| {
                let disabled = if id == "gamma" {
                    gates.item_disabled.clone()
                } else {
                    StateCell::default()
                };
                definition.item.configure(ctx, &disabled)?;
                at(definition.item.as_mut(), index as f32 * 36.0, 0.0);
                definition.item.width(px(16.0)).height(px(16.0));
                let checkbox = &mut definition.checkbox;
                let state = CheckableState::default();
                state.value.set(id.to_owned());
                state.unchecked_value.set(Some(format!("unchecked-{id}")));
                let parent = id == "parent";
                let checked_events = report.events.clone();
                checkbox.configure_grouped(
                    ctx,
                    &theme,
                    &state,
                    CheckboxRenderProps {
                        checkbox: CheckboxProps {
                            accessible_name: id,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    if parent {
                        CheckboxGroupMember::Parent(&group_context)
                    } else {
                        CheckboxGroupMember::Item(&group_context)
                    },
                    CheckableEvents::new(move |next, _| {
                        checked_events
                            .borrow_mut()
                            .push(json!(["checked", id, next]));
                        Ok(if gates.cancel_item.get_val() {
                            ChangeDecision::Cancel
                        } else {
                            ChangeDecision::Accept
                        })
                    }),
                )?;
                checkbox.automation_id(id);
                at(checkbox.as_mut(), 0.0, 0.0);
                form.bind(
                    ctx,
                    checkbox.as_ref(),
                    FieldProps {
                        name: Some(match id {
                            "parent" => "master",
                            "one" | "two" => "plain",
                            _ => "whole",
                        }),
                    },
                )?;
                report.inputs.borrow_mut().push((id, checkbox.context()));
                Ok(())
            })?;
    }
    Ok(())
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
        self.form
            .configure(ctx, Default::default(), Default::default())?;
        let form = self.form.context();
        let gates = Gates::default();
        gates.item_disabled.set(true);
        let report = Report::default();

        let mut whole = CheckboxGroupState::new(keys(&["beta", "gamma"]));
        whole
            .all_values
            .set(Some(keys(&["alpha", "beta", "gamma"])));
        whole.disabled = gates.disabled.clone();
        let events = report.events.clone();
        let cancel = gates.cancel_group.clone();
        self.whole.configure(
            ctx,
            &whole,
            "Whole",
            CheckboxGroupEvents::new(move |next, _| {
                events.borrow_mut().push(json!(["values", "whole", next]));
                Ok(if cancel.get_val() {
                    ChangeDecision::Cancel
                } else {
                    ChangeDecision::Accept
                })
            }),
        )?;
        at(self.whole.as_mut(), 24.0, 30.0);
        self.whole
            .width(px(144.))
            .height(px(16.))
            .automation_id("whole");
        attach_members(&self.whole, &IDS[..4], &form, &theme, &gates, &report)?;

        let plain = State::new(keys(&["one"]));
        let published = plain.clone();
        let events = report.events.clone();
        let accept = gates.accept_plain.clone();
        self.plain.configure(
            ctx,
            &CheckboxGroupState::controlled(plain.clone()),
            "Plain",
            CheckboxGroupEvents::new(move |next, _| {
                events.borrow_mut().push(json!(["values", "plain", next]));
                if accept.get_val() {
                    published.set_if_changed(next.to_vec());
                }
                Ok(ChangeDecision::Accept)
            }),
        )?;
        at(self.plain.as_mut(), 24.0, 76.0);
        self.plain
            .width(px(72.))
            .height(px(16.))
            .automation_id("plain");
        attach_members(&self.plain, &IDS[4..], &form, &theme, &gates, &report)?;

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            if let Some(patch) = step.get("patch").cloned() {
                let (gates, plain) = (gates.clone(), plain.clone());
                let command = format!("patch-{}", step["phase"].as_str().unwrap());
                ctx.register_command(
                    self.id(),
                    &Command::new(command, "Configure Checkbox group", move |_| {
                        gates.patch(&patch, &plain)
                    }),
                )?;
            }
        }
        let reset = form.clone();
        ctx.register_command(
            self.id(),
            &Command::new("reset", "Reset the native inputs", move |event| {
                reset.reset(event)?;
                Ok(())
            }),
        )?;
        let output = State::new(String::new());
        let published = output.clone();
        let (whole, plain) = (self.whole.context(), self.plain.context());
        ctx.register_command(
            self.id(),
            &Command::new("report", "Read Checkbox group state", move |event| {
                let entries = form.data(&event.build_context()?)?.entries;
                published.set(
                    json!({
                        "values": [whole.values()?, plain.values()?],
                        "events": report.events(), "entries": entries, "inputs": report.inputs()?,
                    })
                    .to_string(),
                );
                Ok(())
            }),
        )?;
        self.root
            .automation_id("report")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(output.get_ref().clone())
            }));
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let directory = PathBuf::from(std::env::var("SHADCN_CHECKBOX_GROUP_ARTIFACTS")?);
    let idle = Duration::from_secs(4);
    ui.wait_for_id("two").visible().await?;
    let mut states = Vec::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().unwrap();
        if step.get("patch").is_some() {
            ui.invoke_command(format!("patch-{phase}")).await?;
            ui.wait_until_idle(idle).await?;
        }
        if let Some(id) = step["click"].as_str() {
            let snapshot = ui.semantics_snapshot().await?;
            let bounds = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
            ui.click(
                (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
                MouseButton::Left,
            )
            .await?;
        }
        if step["reset"] == true {
            ui.invoke_command("reset").await?;
        }
        ui.wait_until_idle(idle).await?;
        ui.invoke_command("report").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(report)) = &snapshot
            .unique_node_by_automation_id("report")
            .unwrap()
            .value
        else {
            anyhow::bail!("CheckboxGroup report is missing");
        };
        let report: Value = serde_json::from_str(report)?;
        for id in ["whole", "plain"] {
            assert_eq!(
                snapshot.unique_node_by_automation_id(id).unwrap().role,
                SemanticRole::Group
            );
        }
        let links = snapshot
            .unique_node_by_automation_id("parent")
            .unwrap()
            .controls
            .iter()
            .map(|target| {
                IDS.into_iter().find(|id| {
                    snapshot
                        .unique_node_by_automation_id(id)
                        .is_some_and(|node| node.id == *target)
                })
            })
            .collect::<Vec<_>>();
        let mut focused = None;
        let mut items = Vec::new();
        for id in IDS {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            assert_eq!(node.role, SemanticRole::Checkbox);
            if node.focused {
                focused = Some(id);
            }
            let mut item = report["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["id"] == id)
                .unwrap()
                .clone();
            let bounds = node.bounds;
            item["bounds"] = json!([bounds.x, bounds.y, bounds.width, bounds.height]);
            item["checked"] = json!(if node.indeterminate == Some(true) {
                "mixed"
            } else if node.checked == Some(true) {
                "true"
            } else {
                "false"
            });
            item["disabled"] = json!(node.disabled);
            items.push(item);
        }
        states.push(json!({
            "phase": phase, "values": report["values"], "events": report["events"],
            "links": links, "focused": focused, "entries": report["entries"], "items": items,
        }));
        if CAPTURES.contains(&phase) {
            ui.screenshot_logical((0, 0, 200, 122))
                .await?
                .save(directory.join(format!("native-{phase}.png")))?;
        }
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
    let mut window = Window::new(WindowConfig {
        title: "CheckboxGroup".into(),
        width: 200,
        height: 122,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CHECKBOX_GROUP_ARTIFACTS").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("checkbox-group").step("Selection, form, and focus", capture),
        );
    }
    AppRunner::new(App { window }).run(())
}
