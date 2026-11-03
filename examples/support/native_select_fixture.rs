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
use std::{any::Any, cell::RefCell, rc::Rc};
#[component(hierarchy:root {select})]
pub struct Case {
    #[child]
    pub root: DynChildren,
    #[child]
    pub select: NativeSelect,
    #[default(Vec::new())]
    subscriptions: Vec<Box<dyn Any>>,
}
fn option(
    ctx: &mut BuildContext,
    option: &mut NativeSelectOption,
    context: &NativeSelectContext,
    spec: &Value,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let disabled = gfx_ui_shadcn::gfx_ui::var::StateCell::new(spec["disabled"] == true);
    let hidden = gfx_ui_shadcn::gfx_ui::var::StateCell::new(spec["hidden"] == true);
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
        let actual = context.actual_selection()?;
        let output = State::new(String::new());
        self.root.semantic_value(&output);
        let reports = Rc::new(RefCell::new(Vec::<Value>::new()));
        let publish: Rc<dyn Fn() -> anyhow::Result<()>> = Rc::new({
            let output = output.clone();
            let context = context.clone();
            let reports = reports.clone();
            move || {
                let s = context.snapshot()?;
                let f = context.form_snapshot(Some("fruit"))?;
                output.set_if_changed(json!({"value":s.value,"index":s.selected_index.map_or(-1,|i|i as i64),"values":s.selected_values,"entries":f.entries,"valueMissing":f.value_missing,"valid":f.valid,"willValidate":f.will_validate,"events":reports.borrow().clone()}).to_string());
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
            move |kind, e| {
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
                            group
                                .body_mut()
                                .handle()
                                .push_with::<NativeSelectOption, _>(move |o, ctx| {
                                    option(ctx, o, &context, &row)
                                })
                                .map_err(anyhow::Error::from)?;
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            } else {
                self.select
                    .body_mut()
                    .handle()
                    .push_with::<NativeSelectOption, _>(move |o, ctx| {
                        option(ctx, o, &context, &node)
                    })
                    .map_err(anyhow::Error::from)?;
            }
        }
        publish()?;
        Ok(())
    }
}
