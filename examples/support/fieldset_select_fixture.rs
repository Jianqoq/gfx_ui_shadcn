//! Actual retained NativeSelect/FieldSet scene shared by semantic tests and the real-window driver.
use gfx_ui_shadcn::{
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    form::{FieldProps, Form, FormContext},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    native_select::{
        NativeSelect, NativeSelectContext, NativeSelectEvents, NativeSelectOption,
        NativeSelectOptionProps, NativeSelectProps, NativeSelectState,
    },
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub const OPERATIONS: [&str; 13] = [
    "initial",
    "inner-disabled",
    "clear-disabled",
    "own-disabled",
    "inner-enabled",
    "own-enabled",
    "restore",
    "outer-disabled",
    "disabled-option",
    "outer-enabled",
    "placeholder",
    "inner-disabled-placeholder",
    "reset",
];
#[component(hierarchy:root {form {outer}},prepare:prepare)]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub form: Form,
    #[child]
    pub outer: FieldSet,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new("{}".to_owned()))]
    text: State<String>,
}
pub struct Reading {
    pub name: &'static str,
    pub control: NativeSelectContext,
    pub disabled: Box<dyn Fn() -> bool>,
}
pub type Readings = Rc<RefCell<Vec<Reading>>>;
#[derive(Clone, Default)]
pub struct Fixture {
    pub own: StateCell<bool>,
    pub inner: StateCell<bool>,
    pub outer: StateCell<bool>,
    pub controls: Readings,
    events: Rc<RefCell<Vec<String>>>,
}
impl Fixture {
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "inner-disabled" | "inner-disabled-placeholder" => self.inner.set(true),
            "own-disabled" => self.own.set(true),
            "inner-enabled" => self.inner.set(false),
            "own-enabled" => self.own.set(false),
            "outer-disabled" => self.outer.set(true),
            "outer-enabled" => self.outer.set(false),
            "clear-disabled" | "restore" | "disabled-option" | "placeholder" | "reset" => {
                for reading in self.controls.borrow().iter() {
                    if op == "reset" {
                        reading.control.reset()?;
                    } else {
                        reading.control.set_selected_index(match op {
                            "restore" => Some(2),
                            "disabled-option" => Some(3),
                            "placeholder" => Some(0),
                            _ => None,
                        })?;
                    }
                }
            }
            _ => anyhow::bail!("Unknown FieldSet/NativeSelect operation: {op}"),
        }
        Ok(())
    }
    pub fn read(&self, ctx: &BuildContext, owner: &FormContext) -> anyhow::Result<Value> {
        let controls = self.controls.borrow().iter().map(|reading| {
            let snapshot = reading.control.snapshot()?;
            let form = reading.control.form_snapshot(Some(reading.name))?;
            Ok(json!({"name":reading.name,"value":snapshot.value,"index":snapshot.selected_index.map_or(-1,|i|i as i64),
                "values":snapshot.selected_values,"disabled":reading.control.state()?.disabled.get_val(),
                "effectiveDisabled":(reading.disabled)(),"willValidate":form.will_validate,
                "valueMissing":form.value_missing,"valid":form.valid}))
        }).collect::<anyhow::Result<Vec<_>>>()?;
        Ok(
            json!({"state":{"own":self.own.get_val(),"inner":self.inner.get_val(),"outer":self.outer.get_val()},
            "events":self.events.borrow().clone(),"controls":controls,
            "form":{"entries":owner.data(ctx)?.entries,"valid":owner.check_validity(ctx)?}}),
        )
    }
}
fn append(
    parent: &DynChildren,
    owner: FormContext,
    theme: Theme,
    spec: Value,
    name: &'static str,
    fixture: Fixture,
) {
    parent
        .handle()
        .push_with::<NativeSelect, _>(move |select, ctx| {
            let mut state = if spec["multiple"] == true {
                NativeSelectState::multiple(
                    spec["value"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap().to_owned())
                        .collect(),
                )
            } else {
                NativeSelectState::single(spec["value"].as_str().unwrap())
            };
            state.disabled = fixture.own.clone();
            state.required.set(spec["required"].as_bool().unwrap());
            let input = fixture.events.clone();
            let change = fixture.events.clone();
            select.configure(
                ctx,
                &theme,
                &state,
                NativeSelectProps {
                    accessible_name: Some(name),
                    ..Default::default()
                },
                NativeSelectEvents {
                    on_input: Some(Rc::new(move |_| {
                        input.borrow_mut().push(format!("{name}-input"));
                        Ok(())
                    })),
                    on_change: Some(Rc::new(move |_| {
                        change.borrow_mut().push(format!("{name}-change"));
                        Ok(())
                    })),
                },
            )?;
            select.automation_id(name);
            let control = select.context();
            owner.bind(ctx, select.as_ref(), FieldProps { name: Some(name) })?;
            for (value, label) in [
                ("", "Select a fruit"),
                ("a", "Apple"),
                ("b", "Banana"),
                ("c", "Cherry"),
            ] {
                let context = control.clone();
                select
                    .body_mut()
                    .handle()
                    .push_with::<NativeSelectOption, _>(move |option, ctx| {
                        let disabled = StateCell::new(value == "c");
                        option.configure(
                            ctx,
                            &context,
                            NativeSelectOptionProps {
                                disabled: Some(&disabled),
                                ..NativeSelectOptionProps::new(value, label)
                            },
                        )?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
            }
            let handle = select.interaction_handle();
            fixture.controls.borrow_mut().push(Reading {
                name,
                control,
                disabled: Box::new(move || !handle.is_enabled()),
            });
            Ok(())
        })
        .unwrap();
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &Value,
    ) -> anyhow::Result<()> {
        self.form
            .configure(ctx, Default::default(), Default::default())?;
        self.root
            .color(theme.tokens.get_val().background)
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column());
        self.root
            .automation_id("fieldset-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.outer
            .configure(theme, Some(&self.fixture.outer), GroupKind::Default);
        self.form.width(pct(100.)).flex_direction(flex_column());
        let owner = self.form.context();
        let state = self.fixture.clone();
        let theme = theme.clone();
        let spec = spec.clone();
        self.outer
            .content
            .handle()
            .push_with::<FieldSet, _>(move |fieldset, _| {
                fieldset.configure(&theme, Some(&state.inner), GroupKind::Default);
                fieldset.legend.configure(
                    &theme,
                    FieldTextProps {
                        custom: true,
                        ..Default::default()
                    },
                    LegendVariant::Legend,
                );
                append(
                    fieldset.legend.content.as_ref(),
                    owner.clone(),
                    theme.clone(),
                    spec.clone(),
                    "legend",
                    state.clone(),
                );
                append(
                    fieldset.content.as_ref(),
                    owner.clone(),
                    theme.clone(),
                    spec.clone(),
                    "body",
                    state.clone(),
                );
                Ok(())
            })?;
        let commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let state = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("fieldset.{op}"), op, move |_| {
                    state.apply(op)?;
                    Ok(())
                })
            })
            .collect::<Vec<_>>();
        let root = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(root, command)?;
            }
            Ok(())
        });
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.text
            .set_if_changed(self.fixture.read(ctx, &self.form.context())?.to_string());
        Ok(())
    }
}
