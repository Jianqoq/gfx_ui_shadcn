//! Real Select Root, Trigger and lazy Portal composition with independent native FieldSet scopes.
use gfx_ui_shadcn::{
    checkable::{CheckableContext, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    form::{FieldProps, Form, FormContext},
    gfx_ui::{
        build::{BuildContext, InteractionHandle, Widget},
        elements::{DynChildren, DynChildrenHandle, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectContext, SelectEvents, SelectItem, SelectItemProps,
        SelectSelection, SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
pub const OPERATIONS: [&str; 14] = [
    "initial",
    "outer-disabled",
    "inner-disabled",
    "empty",
    "own-disabled",
    "inner-enabled",
    "own-enabled",
    "outer-enabled",
    "selected",
    "read-only",
    "required-off",
    "read-only-off",
    "trigger-disabled",
    "trigger-enabled",
];
#[component(hierarchy:root {form {outside outer}})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub form: Form,
    #[child]
    outside: DynChildren,
    #[child]
    outer: FieldSet,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new("{}".to_owned()))]
    text: State<String>,
}
#[component(hierarchy:root {items check})]
struct PopupBody {
    #[child]
    root: Rect,
    #[child]
    items: DynChildren,
    #[child]
    check: Checkbox,
}
#[derive(Clone)]
pub struct Fixture {
    pub state: SelectState,
    pub outer: StateCell<bool>,
    pub inner: StateCell<bool>,
    pub trigger_own: StateCell<bool>,
    pub context: Rc<RefCell<Option<SelectContext>>>,
    trigger: Rc<RefCell<Option<InteractionHandle>>>,
    pub probe: Rc<RefCell<Option<CheckableContext>>>,
    zones: Rc<RefCell<HashMap<String, DynChildrenHandle>>>,
    name: Option<String>,
    native: bool,
    popup: bool,
}
impl Default for Fixture {
    fn default() -> Self {
        Self::new(&json!({}))
    }
}
impl Fixture {
    fn new(spec: &Value) -> Self {
        let value = if spec["multiple"] == true {
            SelectSelection::Multiple(spec["value"].as_array().map_or_else(Vec::new, |a| {
                a.iter().map(|v| v.as_str().unwrap().to_owned()).collect()
            }))
        } else {
            SelectSelection::Single(spec["value"].as_str().map(str::to_owned))
        };
        let state =
            SelectState::with_serializers(value, |v: &String| v.to_uppercase(), String::clone);
        state.required.set(spec["required"] == true);
        state.invalid.set(spec["invalid"] == true);
        state.modal.set(false);
        state.open.set(spec["popup"] == true);
        Self {
            state,
            outer: StateCell::new(spec["outer"] == true),
            inner: StateCell::new(spec["inner"] == true),
            trigger_own: StateCell::new(spec["triggerOwn"] == true),
            context: Rc::default(),
            trigger: Rc::default(),
            probe: Rc::default(),
            zones: Rc::default(),
            name: spec
                .get("fieldName")
                .map_or(Some("fruit".to_owned()), |v| v.as_str().map(str::to_owned)),
            native: spec["native"] != false,
            popup: spec["popup"] == true,
        }
    }
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "outer-disabled" => self.outer.set(true),
            "inner-disabled" => self.inner.set(true),
            "empty" => {
                let multiple = self.state.value.get_ref().multiple();
                self.state.value.set(if multiple {
                    SelectSelection::Multiple(vec![])
                } else {
                    SelectSelection::Single(None)
                });
            }
            "own-disabled" => self.state.disabled.set(true),
            "inner-enabled" => self.inner.set(false),
            "own-enabled" => self.state.disabled.set(false),
            "outer-enabled" => self.outer.set(false),
            "selected" => {
                let multiple = self.state.value.get_ref().multiple();
                self.state.value.set(if multiple {
                    SelectSelection::Multiple(vec!["b".into(), "a".into()])
                } else {
                    SelectSelection::Single(Some("b".into()))
                });
            }
            "read-only" => self.state.read_only.set(true),
            "required-off" => self.state.required.set(false),
            "read-only-off" => self.state.read_only.set(false),
            "trigger-disabled" => self.trigger_own.set(true),
            "trigger-enabled" => self.trigger_own.set(false),
            _ => anyhow::bail!("Unknown Select/FieldSet operation: {op}"),
        }
        Ok(())
    }
    pub fn read(&self, ctx: &BuildContext, form: &FormContext) -> anyhow::Result<Value> {
        let borrow = self.context.borrow();
        let owner = borrow
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Select fixture has not mounted"))?;
        let input = owner.form_snapshot(self.name.as_deref())?;
        let probe = self
            .probe
            .borrow()
            .as_ref()
            .map(|p| {
                p.snapshot()
                    .map(|s| json!({"inputDisabled":s.input_disabled}))
            })
            .transpose()?;
        Ok(
            json!({"disabled":owner.state()?.disabled.get_val(),"inputDisabled":owner.input_disabled()?,
            "snapshot":{"entries":input.entries,"willValidate":input.will_validate,"valueMissing":input.value_missing,"valid":input.valid},
            "triggerEnabled":self.trigger.borrow().as_ref().ok_or_else(||anyhow::anyhow!("Select trigger has not mounted"))?.is_enabled(),
            "probe":probe,"form":{"entries":form.data(ctx)?.entries,"valid":form.check_validity(ctx)?}}),
        )
    }
}
fn append_trigger(
    target: DynChildrenHandle,
    owner: SelectContext,
    theme: Theme,
    fixture: Fixture,
) -> anyhow::Result<()> {
    target.push_with::<SelectTrigger<String, SelectValue>, _>(move |trigger, ctx| {
        trigger.configure(
            ctx,
            &theme,
            &owner,
            SelectTriggerProps {
                accessible_name: Some("Fruit"),
                disabled: Some(&fixture.trigger_own),
                native_button: fixture.native,
                ..Default::default()
            },
        )?;
        trigger
            .content_mut()
            .configure(ctx, &owner, "Choose fruit")?;
        trigger.width(px(240.)).automation_id("trigger");
        fixture.trigger.replace(Some(trigger.interaction_handle()));
        Ok(())
    })?;
    Ok(())
}
fn content(
    select: &mut Select,
    ctx: &BuildContext,
    theme: &Theme,
    fixture: Fixture,
) -> anyhow::Result<()> {
    let body_theme = theme.clone();
    select.set_content::<PopupBody, _>(
        ctx,
        theme,
        SelectContentProps {
            align_item_with_trigger: false,
            viewport: Some(StateCell::new((600., 540.))),
            ..Default::default()
        },
        move |content, ctx, owner| {
            content.body_mut().root.flex_direction(flex_column());
            content
                .body_mut()
                .items
                .width(pct(100.))
                .flex_direction(flex_column());
            for value in ["a", "b", "c"] {
                let owner = owner.clone();
                let theme = body_theme.clone();
                content
                    .body_mut()
                    .items
                    .handle()
                    .push_with::<SelectItem, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &theme,
                            &owner,
                            SelectItemProps::new(value.to_owned(), &value.to_uppercase()),
                        )?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
            }
            if fixture.popup {
                content.body_mut().check.configure(
                    ctx,
                    &body_theme,
                    &CheckableState::default(),
                    CheckboxProps {
                        accessible_name: "Portal probe",
                        ..Default::default()
                    },
                    Default::default(),
                )?;
                content.body_mut().check.automation_id("portal-probe");
                fixture
                    .probe
                    .replace(Some(content.body_mut().check.context()));
            } else {
                content.body_mut().check.visible(false);
            }
            Ok(())
        },
    )?;
    Ok(())
}
fn register_zone(
    name: &str,
    handle: DynChildrenHandle,
    theme: Theme,
    spec: Value,
    fixture: Fixture,
    form: FormContext,
) -> anyhow::Result<()> {
    fixture.zones.borrow_mut().insert(name.to_owned(), handle);
    if fixture.zones.borrow().len() != 5 {
        return Ok(());
    }
    let target = fixture.zones.borrow()[spec["root"].as_str().unwrap()].clone();
    target.push_with::<Select, _>(move |select, ctx| {
        select.configure(ctx, &fixture.state, SelectEvents::default())?;
        let owner = select.context();
        fixture.context.replace(Some(owner.clone()));
        form.bind(
            ctx,
            select.as_ref(),
            FieldProps {
                name: fixture.name.as_deref(),
            },
        )?;
        let target = fixture.zones.borrow()[spec["trigger"].as_str().unwrap()].clone();
        append_trigger(target, owner, theme.clone(), fixture.clone())?;
        content(select, ctx, &theme, fixture.clone())?;
        Ok(())
    })?;
    Ok(())
}

fn zone(
    parent: DynChildrenHandle,
    name: &'static str,
    theme: Theme,
    spec: Value,
    fixture: Fixture,
    form: FormContext,
) -> anyhow::Result<()> {
    parent.push_with::<DynChildren, _>(move |zone, _| {
        zone.width(px(280.)).min_height(px(44.));
        register_zone(
            name,
            zone.handle(),
            theme.clone(),
            spec.clone(),
            fixture.clone(),
            form.clone(),
        )?;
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
            .automation_id("select-fieldset-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.form.width(pct(100.)).flex_direction(flex_column());
        self.outside.width(px(280.)).min_height(px(44.));
        register_zone(
            "outside",
            self.outside.handle(),
            theme.clone(),
            spec.clone(),
            self.fixture.clone(),
            self.form.context(),
        )?;
        self.outer
            .configure(theme, Some(&self.fixture.outer), GroupKind::Default);
        self.outer.legend.configure(
            theme,
            FieldTextProps {
                custom: true,
                ..Default::default()
            },
            LegendVariant::Legend,
        );
        zone(
            self.outer.legend.content.handle(),
            "legend",
            theme.clone(),
            spec.clone(),
            self.fixture.clone(),
            self.form.context(),
        )?;
        zone(
            self.outer.content.handle(),
            "body",
            theme.clone(),
            spec.clone(),
            self.fixture.clone(),
            self.form.context(),
        )?;
        let theme = theme.clone();
        let spec = spec.clone();
        let fixture = self.fixture.clone();
        let form = self.form.context();
        self.outer
            .content
            .handle()
            .push_with::<FieldSet, _>(move |inner, _| {
                inner.configure(&theme, Some(&fixture.inner), GroupKind::Default);
                inner.legend.configure(
                    &theme,
                    FieldTextProps {
                        custom: true,
                        ..Default::default()
                    },
                    LegendVariant::Legend,
                );
                zone(
                    inner.legend.content.handle(),
                    "inner-legend",
                    theme.clone(),
                    spec.clone(),
                    fixture.clone(),
                    form.clone(),
                )?;
                zone(
                    inner.content.handle(),
                    "inner-body",
                    theme.clone(),
                    spec.clone(),
                    fixture.clone(),
                    form.clone(),
                )?;
                Ok(())
            })?;
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let fixture = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(
                    format!("select-fieldset.{op}"),
                    op,
                    move |_| fixture.apply(op),
                )
            })
            .collect::<Vec<_>>();
        let fixture = self.fixture.clone();
        let form = self.form.context();
        let text = self.text.clone();
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "select-fieldset.read",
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
