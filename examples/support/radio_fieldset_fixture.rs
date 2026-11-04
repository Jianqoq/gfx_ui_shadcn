//! Real RadioGroup/FieldSet parts shared by semantic and actual-window scope acceptance.
use gfx_ui_shadcn::{
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    form::{FieldProps, Form, FormContext},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildrenHandle, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    radio_group::{
        RadioGroup, RadioGroupContext, RadioGroupEvents, RadioGroupItem, RadioGroupItemContext,
        RadioGroupItemProps, RadioGroupItemState, RadioGroupProps, RadioGroupState,
    },
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub const OPERATIONS: [&str; 15] = [
    "initial",
    "outer-disabled",
    "inner-disabled",
    "select-a",
    "own-a-disabled",
    "select-b",
    "group-disabled",
    "outer-enabled",
    "group-enabled",
    "inner-enabled",
    "own-a-enabled",
    "clear",
    "read-only",
    "optional",
    "select-c",
];
#[component(hierarchy:root {form {outer}})]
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
pub struct Input {
    pub context: RadioGroupItemContext,
    enabled: Box<dyn Fn() -> bool>,
}
#[derive(Clone, Default)]
pub struct Fixture {
    pub state: RadioGroupState,
    pub outer: StateCell<bool>,
    pub inner: StateCell<bool>,
    pub own_a: StateCell<bool>,
    pub own_b: StateCell<bool>,
    pub inputs: Rc<RefCell<Vec<Input>>>,
    pub group: Rc<RefCell<Option<RadioGroupContext>>>,
    name: Option<String>,
    native: bool,
    callback: Option<String>,
    events: Rc<RefCell<Vec<String>>>,
}
impl Fixture {
    fn new(spec: &Value) -> Self {
        let state = RadioGroupState::new(spec["value"].as_str().map(str::to_owned));
        state.required.set(spec["required"] == true);
        state.read_only.set(spec["readOnly"] == true);
        Self {
            state,
            outer: StateCell::new(spec["outer"] == true),
            inner: StateCell::new(spec["inner"] == true),
            own_a: StateCell::new(spec["ownA"] == true),
            own_b: StateCell::new(spec["ownB"] == true),
            name: spec
                .get("fieldName")
                .map_or(Some("account".to_owned()), |v| {
                    v.as_str().map(str::to_owned)
                }),
            native: spec["native"] == true,
            callback: spec["callback"].as_str().map(str::to_owned),
            ..Default::default()
        }
    }
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "outer-disabled" => self.outer.set(true),
            "inner-disabled" => self.inner.set(true),
            "select-a" => self.state.value.set(Some("a".into())),
            "own-a-disabled" => self.own_a.set(true),
            "select-b" => self.state.value.set(Some("b".into())),
            "group-disabled" => self.state.disabled.set(true),
            "outer-enabled" => self.outer.set(false),
            "group-enabled" => self.state.disabled.set(false),
            "inner-enabled" => self.inner.set(false),
            "own-a-enabled" => self.own_a.set(false),
            "clear" => self.state.value.set(None),
            "read-only" => self.state.read_only.set(true),
            "optional" => self.state.required.set(false),
            "select-c" => self.state.value.set(Some("c".into())),
            _ => anyhow::bail!("Unknown Radio/FieldSet operation: {op}"),
        }
        Ok(())
    }
    pub fn read(&self, ctx: &BuildContext, form: &FormContext) -> anyhow::Result<Value> {
        let mut controls=self.inputs.borrow().iter().map(|input|{
            let s=input.context.snapshot()?;
            Ok(json!({"value":s.value,"checked":s.checked,"disabled":s.disabled,"inputDisabled":s.input_disabled,
                "nativeDisabled":s.native_disabled,"rootEnabled":(input.enabled)(),"required":s.required,"readOnly":s.read_only}))
        }).collect::<anyhow::Result<Vec<_>>>()?;
        controls.sort_by(|a, b| a["value"].as_str().cmp(&b["value"].as_str()));
        Ok(
            json!({"controls":controls,"events":self.events.borrow().clone(),"form":{"entries":form.data(ctx)?.entries,"valid":form.check_validity(ctx)?}}),
        )
    }
}
fn append_item(
    parent: DynChildrenHandle,
    owner: RadioGroupContext,
    theme: Theme,
    fixture: Fixture,
    value: &'static str,
) -> anyhow::Result<()> {
    parent.push_with::<RadioGroupItem, _>(move |item, ctx| {
        let own = RadioGroupItemState {
            disabled: match value {
                "a" => fixture.own_a.clone(),
                "b" => fixture.own_b.clone(),
                _ => StateCell::new(false),
            },
            ..Default::default()
        };
        item.configure(
            ctx,
            &theme,
            &own,
            RadioGroupItemProps {
                group: Some(&owner),
                accessible_name: Some(value),
                native_button: fixture.native,
                ..RadioGroupItemProps::new(value.to_owned())
            },
        )?;
        item.automation_id(format!("radio-{value}"));
        let handle = item.interaction_handle();
        fixture.inputs.borrow_mut().push(Input {
            context: item.context(),
            enabled: Box::new(move || handle.is_enabled()),
        });
        Ok(())
    })?;
    Ok(())
}
fn append_group(
    parent: DynChildrenHandle,
    form: FormContext,
    theme: Theme,
    spec: Value,
    fixture: Fixture,
) -> anyhow::Result<()> {
    parent.push_with::<RadioGroup, _>(move |group, ctx| {
        let state = fixture.state.clone();
        let events = fixture.events.clone();
        let callback = fixture.callback.clone();
        group.configure(
            ctx,
            &theme,
            &fixture.state,
            RadioGroupProps {
                name: fixture.name.as_deref(),
                ..Default::default()
            },
            RadioGroupEvents::new(move |value: &String, _| {
                events.borrow_mut().push(value.clone());
                match callback.as_deref() {
                    Some("disable") => state.disabled.set(true),
                    Some("readonly") => state.read_only.set(true),
                    _ => {}
                }
                Ok(gfx_ui_shadcn::checkable::ChangeDecision::Accept)
            }),
        )?;
        let owner = group.context();
        fixture.group.replace(Some(owner.clone()));
        form.bind(
            ctx,
            group.as_ref(),
            FieldProps {
                name: fixture.name.as_deref(),
            },
        )?;
        if spec["split"] == true {
            let owner = owner.clone();
            let theme = theme.clone();
            let fixture = fixture.clone();
            group
                .handle()
                .push_with::<FieldSet, _>(move |set, _| {
                    set.configure(&theme, Some(&fixture.inner), GroupKind::Default);
                    set.legend.configure(
                        &theme,
                        FieldTextProps {
                            custom: true,
                            ..Default::default()
                        },
                        LegendVariant::Legend,
                    );
                    append_item(
                        set.legend.content.handle(),
                        owner.clone(),
                        theme.clone(),
                        fixture.clone(),
                        "a",
                    )?;
                    append_item(
                        set.content.handle(),
                        owner.clone(),
                        theme.clone(),
                        fixture.clone(),
                        "b",
                    )?;
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
        } else {
            for value in ["a", "b"] {
                append_item(
                    group.handle(),
                    owner.clone(),
                    theme.clone(),
                    fixture.clone(),
                    value,
                )?;
            }
        }
        append_item(group.handle(), owner, theme.clone(), fixture.clone(), "c")?;
        Ok(())
    })?;
    Ok(())
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &Value,
    ) -> anyhow::Result<()> {
        self.fixture = Fixture::new(spec);
        self.form
            .configure(ctx, Default::default(), Default::default())?;
        self.root
            .color(theme.tokens.get_val().background)
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column());
        self.root
            .automation_id("radio-fieldset-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.form.width(pct(100.)).flex_direction(flex_column());
        self.outer
            .configure(theme, Some(&self.fixture.outer), GroupKind::Default);
        let legend = spec["legend"] == true;
        self.outer.legend.configure(
            theme,
            FieldTextProps {
                text: if legend { "" } else { "Accounts" },
                custom: legend,
            },
            LegendVariant::Legend,
        );
        append_group(
            if legend {
                self.outer.legend.content.handle()
            } else {
                self.outer.content.handle()
            },
            self.form.context(),
            theme.clone(),
            spec.clone(),
            self.fixture.clone(),
        )?;
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let fixture = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("radio-fieldset.{op}"), op, move |_| {
                    fixture.apply(op)
                })
            })
            .collect::<Vec<_>>();
        let fixture = self.fixture.clone();
        let text = self.text.clone();
        let form = self.form.context();
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "radio-fieldset.read",
            "Read native scope",
            move |event| {
                let ctx = event.build_context()?;
                text.set_if_changed(fixture.read(&ctx, &form)?.to_string());
                Ok(())
            },
        ));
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
}
