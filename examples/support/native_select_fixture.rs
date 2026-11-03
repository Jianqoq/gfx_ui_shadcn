//! Untouched official-source cases drive actual independently authored Rust native parts.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::DynChildren,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::State,
    },
    native_select::*,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{any::Any, cell::RefCell, collections::HashMap, rc::Rc};
type Mutation = Rc<dyn Fn() -> anyhow::Result<()>>;
type Mutations = Rc<RefCell<HashMap<String, Mutation>>>;
#[component(hierarchy:root {select})]
pub struct Case {
    #[child]
    pub root: DynChildren,
    #[child]
    pub select: NativeSelect,
    #[default(Vec::new())]
    subscriptions: Vec<Box<dyn Any>>,
    #[default(Default::default())]
    pub popup_mutations: Mutations,
}
fn option(
    ctx: &mut BuildContext,
    option: &mut NativeSelectOption,
    context: &NativeSelectContext,
    spec: &Value,
    mutations: &Mutations,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let disabled = gfx_ui_shadcn::gfx_ui::var::StateCell::new(spec["disabled"] == true);
    let hidden = gfx_ui_shadcn::gfx_ui::var::StateCell::new(spec["hidden"] == true);
    let disable = disabled.clone();
    mutations.borrow_mut().insert(
        format!("disable-{}", spec["id"].as_str().unwrap()),
        Rc::new(move || {
            disable.set(true);
            Ok(())
        }),
    );
    option.configure(
        ctx,
        context,
        NativeSelectOptionProps {
            text: spec["text"].as_str().unwrap_or_default(),
            value: spec["value"].as_str(),
            label: spec["label"].as_str(),
            disabled: Some(&disabled),
            hidden: Some(&hidden),
            selected: spec["selected"].as_bool(),
            ..Default::default()
        },
    )?;
    option.automation_id(spec["id"].as_str().unwrap());
    Ok(())
}
type Report = Rc<dyn Fn(&str, &NativeSelectEvent) -> anyhow::Result<()>>;
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &Value,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad_top(px(24.))
            .pad_left(px(24.))
            .align_items(align_start())
            .automation_id("case");
        theme.provide_text_style(ctx, self.id())?;
        let selection = |v: &Value| {
            if spec["multiple"] == true {
                NativeSelectValue::Multiple(
                    v.as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect(),
                )
            } else {
                NativeSelectValue::Single(v.as_str().map(str::to_owned))
            }
        };
        let state = if spec.get("controlled").is_some() {
            NativeSelectState::controlled(State::new(selection(&spec["value"])))
        } else if let Some(v) = spec.get("defaultValue") {
            if spec["multiple"] == true {
                NativeSelectState::multiple(selection(v).values().to_vec())
            } else {
                NativeSelectState::single(v.as_str().unwrap())
            }
        } else if spec["multiple"] == true {
            let state = NativeSelectState::default();
            state.multiple.set(true);
            state
        } else {
            NativeSelectState::default()
        };
        state.disabled.set(spec["disabled"] == true);
        state.required.set(spec["required"] == true);
        state.invalid.set(spec["invalid"] == true);
        let context = self.select.context();
        for (name, source) in [
            ("disable-owner", state.disabled.clone()),
            ("multiple-owner", state.multiple.clone()),
        ] {
            self.popup_mutations.borrow_mut().insert(
                name.into(),
                Rc::new(move || {
                    source.set(true);
                    Ok(())
                }),
            );
        }
        for value in ["a", "c", "__missing__"] {
            let owner = context.clone();
            self.popup_mutations.borrow_mut().insert(
                format!("value-{value}"),
                Rc::new(move || owner.set_value(value)),
            );
        }
        let actual = context.actual_selection()?;
        let output = State::new(String::new());
        let input_focused = Rc::new(std::cell::Cell::new(false));
        self.root.semantic_value(&output);
        let reports = Rc::new(RefCell::new(Vec::<Value>::new()));
        let popup_events = Rc::new(RefCell::new(Vec::<Value>::new()));
        let input_focus_events = Rc::new(RefCell::new(Vec::<bool>::new()));
        let publish: Rc<dyn Fn() -> anyhow::Result<()>> = Rc::new({
            let output = output.clone();
            let context = context.clone();
            let reports = reports.clone();
            let popup_events = popup_events.clone();
            let input_focused = input_focused.clone();
            let input_focus_events = input_focus_events.clone();
            move || {
                let s = context.snapshot()?;
                let f = context.form_snapshot(Some("fruit"))?;
                output.set_if_changed(json!({"value":s.value,"index":s.selected_index.map_or(-1,|i|i as i64),"values":s.selected_values,"entries":f.entries,"valueMissing":f.value_missing,"valid":f.valid,"willValidate":f.will_validate,"events":reports.borrow().clone(),"popup_events":popup_events.borrow().clone(),"input_focused":input_focused.get(),"input_focus_events":input_focus_events.borrow().clone()}).to_string());
                Ok(())
            }
        });
        let watch = actual.watch({
            let publish = publish.clone();
            move || {
                publish().unwrap();
            }
        });
        self.subscriptions.push(Box::new(watch));
        let report: Report = Rc::new({
            let reports = reports.clone();
            let publish = publish.clone();
            let popup_events = popup_events.clone();
            let context = context.clone();
            let input_focused = input_focused.clone();
            move |kind, e| {
                input_focus_events.borrow_mut().push(input_focused.get());
                popup_events.borrow_mut().push(json!({"kind":kind,"value":e.value,"index":e.selected_index.map_or(-1,|i|i as i64),"values":e.selected_values,"open":context.is_open()?}));
                reports.borrow_mut().push(json!({"kind":kind,"value":e.value,"index":e.selected_index.map_or(-1,|i|i as i64),"values":e.selected_values}));
                publish()
            }
        });
        self.select.configure(
            ctx,
            theme,
            &state,
            NativeSelectProps {
                accessible_name: Some("Fruit"),
                size: if spec["size"] == "sm" {
                    NativeSelectSize::Sm
                } else {
                    NativeSelectSize::Default
                },
            },
            NativeSelectEvents {
                on_input: Some({
                    let report = report.clone();
                    Rc::new(move |e| report("input", e))
                }),
                on_change: Some({
                    let managed = spec["controlled"] == "managed";
                    let state = state.clone();
                    Rc::new(move |e| {
                        report("change", e)?;
                        if managed {
                            state.value.set(if state.multiple.get_val() {
                                NativeSelectValue::Multiple(e.selected_values.clone())
                            } else {
                                NativeSelectValue::Single(Some(e.value.clone()))
                            });
                        }
                        Ok(())
                    })
                }),
            },
        )?;
        self.select.automation_id("select");
        for node in spec["nodes"].as_array().unwrap() {
            let context = context.clone();
            let node = node.clone();
            let mutations = self.popup_mutations.clone();
            if node.get("options").is_some() {
                self.select
                    .body_mut()
                    .handle()
                    .push_with::<NativeSelectOptGroup, _>(move |group, ctx| {
                        let disabled =
                            gfx_ui_shadcn::gfx_ui::var::StateCell::new(node["disabled"] == true);
                        group.configure(
                            ctx,
                            &context,
                            NativeSelectOptGroupProps {
                                label: node["label"].as_str().unwrap(),
                                disabled: Some(&disabled),
                            },
                        )?;
                        group.automation_id(node["id"].as_str().unwrap());
                        for row in node["options"].as_array().unwrap() {
                            let row = row.clone();
                            let context = context.clone();
                            let mutations = mutations.clone();
                            group
                                .body_mut()
                                .handle()
                                .push_with::<NativeSelectOption, _>(move |o, ctx| {
                                    option(ctx, o, &context, &row, &mutations)
                                })
                                .map_err(anyhow::Error::from)?;
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            } else {
                let id = node["id"].as_str().unwrap().to_owned();
                let host = self.select.body_mut().handle();
                let (child, _) = host
                    .push_with::<NativeSelectOption, _>(move |o, ctx| {
                        option(ctx, o, &context, &node, &mutations)
                    })
                    .map_err(anyhow::Error::from)?;
                self.popup_mutations.borrow_mut().insert(
                    format!("remove-{id}"),
                    Rc::new(move || host.remove(child).map(|_| ()).map_err(anyhow::Error::from)),
                );
            }
        }
        // Programmatic browser mutations use a separate writable fixture endpoint. A generic
        // report container's ValuePattern is read-only on Windows, even with a value handler.
        self.root
            .handle()
            .push_with::<gfx_ui_shadcn::gfx_ui::elements::Rect, _>({
                let mutations = self.popup_mutations.clone();
                move |command, ctx| {
                    command
                        .position(absolute())
                        .inset_left(px(700.))
                        .inset_top(px(400.))
                        .width(px(1.))
                        .height(px(1.))
                        .automation_id("fixture-command")
                        .semantic_role(gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::TextField)
                        .semantic_value("");
                    command.on_set_value_requested(ctx, move |event| {
                        let gfx_ui_shadcn::gfx_ui::semantics::AutomationValue::Text(command) =
                            &event.event.value
                        else {
                            anyhow::bail!("Expected a fixture command")
                        };
                        if command == "blur" {
                            event.request_clear_focus();
                            return Ok(());
                        }
                        let action = mutations
                            .borrow()
                            .get(command)
                            .cloned()
                            .ok_or_else(|| anyhow::anyhow!("Unknown fixture command"))?;
                        action()
                    });
                    Ok(())
                }
            })
            .map_err(anyhow::Error::from)?;
        self.select.on_focused(ctx, {
            let input_focused = input_focused.clone();
            let publish = publish.clone();
            move |_| {
                input_focused.set(true);
                publish()
            }
        });
        self.select.on_blurred(ctx, {
            let publish = publish.clone();
            move |_| {
                input_focused.set(false);
                publish()
            }
        });
        publish()?;
        Ok(())
    }
}
