//! Actual native buttons, preserving their authored disability independently of FieldSet ancestry.
use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionEvents, AccordionItem, AccordionItemEvents, AccordionItemProps,
        AccordionState, AccordionTrigger, AccordionTriggerProps,
    },
    collapsible::{
        Collapsible, CollapsibleEvents, CollapsibleState, CollapsibleTrigger,
        CollapsibleTriggerProps,
    },
    dialog::{DialogAction, DialogActionState, DialogButton, DialogButtonProps},
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    theme::Theme,
    toggle::{Toggle, ToggleProps, ToggleState},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub const OPERATIONS: [&str; 9] = [
    "initial",
    "inner-disabled",
    "own-disabled",
    "inner-enabled",
    "own-enabled",
    "outer-disabled",
    "both-disabled",
    "outer-enabled",
    "restored",
];
#[component(hierarchy:root {outer},prepare:prepare)]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub outer: FieldSet,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new("{}".to_owned()))]
    text: State<String>,
}
#[component(hierarchy:root {accordion {item {accordion_trigger}} collapsible {collapsible_trigger} toggle dialog})]
struct Controls {
    #[child]
    root: Rect,
    #[child]
    accordion: Accordion,
    #[child]
    item: AccordionItem,
    #[child]
    accordion_trigger: AccordionTrigger,
    #[child]
    collapsible: Collapsible,
    #[child]
    collapsible_trigger: CollapsibleTrigger,
    #[child]
    toggle: Toggle,
    #[child]
    dialog: DialogButton,
}
pub struct Reading {
    pub name: String,
    pub disabled: Box<dyn Fn() -> bool>,
}
#[derive(Clone, Default)]
pub struct Fixture {
    pub own: StateCell<bool>,
    pub inner: StateCell<bool>,
    pub outer: StateCell<bool>,
    pub controls: Rc<RefCell<Vec<Reading>>>,
}
impl Fixture {
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "inner-disabled" | "both-disabled" => self.inner.set(true),
            "own-disabled" => self.own.set(true),
            "inner-enabled" | "restored" => self.inner.set(false),
            "own-enabled" => self.own.set(false),
            "outer-disabled" => self.outer.set(true),
            "outer-enabled" => self.outer.set(false),
            _ => anyhow::bail!("Unknown pressable/FieldSet operation: {op}"),
        }
        Ok(())
    }
    pub fn read(&self) -> Value {
        json!({"state":{"own":self.own.get_val(),"inner":self.inner.get_val(),"outer":self.outer.get_val()},
            "controls":self.controls.borrow().iter().map(|r|json!({"name":r.name,"effectiveDisabled":(r.disabled)()})).collect::<Vec<_>>()})
    }
}
fn record(fixture: &Fixture, name: String, widget: &mut impl Widget) {
    widget.automation_id(name.clone());
    let handle = widget.interaction_handle();
    fixture.controls.borrow_mut().push(Reading {
        name,
        disabled: Box::new(move || !handle.is_enabled()),
    });
}
fn append(
    parent: &DynChildren,
    theme: Theme,
    fixture: Fixture,
    prefix: &'static str,
    override_root: bool,
) -> anyhow::Result<()> {
    parent
        .handle()
        .push_with::<Controls, _>(move |controls, ctx| {
            controls
                .root
                .flex_direction(flex_column())
                .gap(px(12.))
                .width(px(320.));
            let mut accordion = AccordionState::default();
            accordion.disabled = fixture.own.clone();
            controls
                .accordion
                .configure(ctx, &accordion, AccordionEvents::default())?;
            controls.item.configure(
                ctx,
                &theme,
                &controls.accordion.context(),
                AccordionItemProps {
                    value: Some("one"),
                    ..Default::default()
                },
                AccordionItemEvents::default(),
            )?;
            controls.accordion_trigger.configure(
                ctx,
                &theme,
                &controls.item.context(),
                AccordionTriggerProps {
                    label: &format!("{prefix} Accordion"),
                    ..Default::default()
                },
            )?;
            let mut collapsible = CollapsibleState::default();
            collapsible.disabled = fixture.own.clone();
            controls
                .collapsible
                .configure(ctx, &collapsible, CollapsibleEvents::default())?;
            controls.collapsible_trigger.configure(
                ctx,
                &controls.collapsible.context(),
                CollapsibleTriggerProps {
                    accessible_name: Some(&format!("{prefix} Collapsible")),
                    disabled: override_root.then_some(false),
                    ..Default::default()
                },
            )?;
            controls
                .collapsible_trigger
                .content_mut()
                .handle()
                .push_with::<gfx_ui_shadcn::gfx_ui::elements::Text, _>(move |text, _| {
                    text.text(format!("{prefix} Collapsible"))
                        .family(gfx_ui_shadcn::theme::FONT_FAMILY)
                        .font_size(14.)
                        .line_height(20.);
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
            controls.toggle.configure(
                ctx,
                &theme,
                &ToggleState {
                    disabled: fixture.own.clone(),
                    ..Default::default()
                },
                ToggleProps {
                    label: &format!("{prefix} Toggle"),
                    ..Default::default()
                },
                Default::default(),
            )?;
            controls.dialog.configure_action(
                ctx,
                &theme,
                DialogButtonProps {
                    label: &format!("{prefix} Dialog"),
                    disabled: Some(&fixture.own),
                    ..Default::default()
                },
                DialogActionState {
                    disabled: &fixture.own,
                    expanded: None,
                    has_popup: true,
                },
                Default::default(),
            )?;
            record(
                &fixture,
                format!("{prefix}-accordion"),
                controls.accordion_trigger.button_mut(),
            );
            record(
                &fixture,
                format!("{prefix}-collapsible"),
                controls.collapsible_trigger.content_mut(),
            );
            record(
                &fixture,
                format!("{prefix}-toggle"),
                controls.toggle.root.as_mut(),
            );
            record(
                &fixture,
                format!("{prefix}-dialog"),
                controls.dialog.root.as_mut(),
            );
            Ok(())
        })?;
    Ok(())
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        name: &str,
    ) -> anyhow::Result<()> {
        self.root
            .color(theme.tokens.get_val().background)
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column());
        self.root
            .automation_id("pressable-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.outer
            .configure(theme, Some(&self.fixture.outer), GroupKind::Default);
        let fixture = self.fixture.clone();
        let theme = theme.clone();
        let override_root = name == "collapsible-override";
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
                append(
                    inner.legend.content.as_ref(),
                    theme.clone(),
                    fixture.clone(),
                    "legend",
                    override_root,
                )?;
                append(
                    inner.content.as_ref(),
                    theme.clone(),
                    fixture.clone(),
                    "body",
                    override_root,
                )?;
                Ok(())
            })?;
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let fixture = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("pressable.{op}"), op, move |_| {
                    fixture.apply(op)?;
                    Ok(())
                })
            })
            .collect::<Vec<_>>();
        // Changing an inner authored flag under an already-disabled outer FieldSet
        // can leave all production paint unchanged. Read explicitly after presented idle.
        let fixture = self.fixture.clone();
        let text = self.text.clone();
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "pressable.read",
            "Read native scope",
            move |_| {
                text.set_if_changed(fixture.read().to_string());
                Ok(())
            },
        ));
        let id = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(id, command)?;
            }
            Ok(())
        });
        Ok(())
    }
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.text.set_if_changed(self.fixture.read().to_string());
        Ok(())
    }
}
