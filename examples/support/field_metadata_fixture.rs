//! Field data-disabled is authored styling metadata, not native disabled ancestry.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    field::{Field, FieldProps, FieldSet, FieldState, GroupKind},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    input::{Input, InputProps, InputState},
    theme::{FONT_FAMILY, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub const OPERATIONS: [&str; 9] = [
    "initial",
    "data-disabled",
    "own-disabled",
    "data-enabled",
    "own-enabled",
    "outer-disabled",
    "data-disabled-in-fieldset",
    "outer-enabled",
    "restored",
];
type Readings = Rc<RefCell<Vec<(String, gfx_ui_shadcn::gfx_ui::build::InteractionHandle)>>>;
#[derive(Clone, Default)]
pub struct Fixture {
    pub data: StateCell<bool>,
    pub own: StateCell<bool>,
    pub outer: StateCell<bool>,
    pub button: StateCell<u32>,
    pub span: StateCell<u32>,
    pub nested: StateCell<u32>,
    controls: Readings,
}
impl Fixture {
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "data-disabled" | "data-disabled-in-fieldset" => self.data.set(true),
            "own-disabled" => self.own.set(true),
            "data-enabled" | "restored" => self.data.set(false),
            "own-enabled" => self.own.set(false),
            "outer-disabled" => self.outer.set(true),
            "outer-enabled" => self.outer.set(false),
            _ => anyhow::bail!("Unknown Field operation {op}"),
        }
        Ok(())
    }
    pub fn read(&self) -> Value {
        json!({"state":{"data":self.data.get_val(),"own":self.own.get_val(),"outer":self.outer.get_val()},
            "events":{"button":self.button.get_val(),"span":self.span.get_val(),"nested":self.nested.get_val()},
            "controls":self.controls.borrow().iter().map(|(name,handle)|json!({"name":name,"disabled":!handle.is_enabled()})).collect::<Vec<_>>()})
    }
    fn record(&self, name: &str, control: &mut impl Widget) {
        control.automation_id(name);
        self.controls
            .borrow_mut()
            .push((name.to_owned(), control.interaction_handle()));
    }
}
fn input(
    control: &mut Box<Input>,
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &InputState,
    fixture: &Fixture,
    name: &str,
) -> anyhow::Result<()> {
    control.configure(
        ctx,
        theme,
        state,
        InputProps {
            accessible_name: name,
            ..Default::default()
        },
        Default::default(),
    )?;
    fixture.record(name, control.as_mut());
    Ok(())
}
fn button(
    control: &mut Box<Button>,
    ctx: &mut BuildContext,
    theme: &Theme,
    fixture: &Fixture,
    nested: bool,
) -> anyhow::Result<()> {
    let count = if nested {
        fixture.nested.clone()
    } else {
        fixture.button.clone()
    };
    control.configure(
        ctx,
        theme,
        ButtonProps {
            label: if nested {
                "Nested action"
            } else {
                "Independent action"
            },
            disabled: Some(&fixture.own),
            ..Default::default()
        },
        ButtonEvents::new(move |_| {
            count.set(count.get_val() + 1);
            Ok(())
        }),
    )?;
    fixture.record(
        if nested { "nested-button" } else { "button" },
        control.as_mut(),
    );
    Ok(())
}
#[component(hierarchy:root {input button})]
struct Nested {
    #[child]
    root: Field,
    #[child]
    input: Input,
    #[child]
    button: Button,
}
#[component(hierarchy:root {input button span {text} bound nested})]
struct Controls {
    #[child]
    root: Field,
    #[child]
    input: Input,
    #[child]
    button: Button,
    #[child]
    span: Rect,
    #[child]
    text: Text,
    #[child]
    bound: Input,
    #[child]
    nested: Nested,
}
impl Controls {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
    ) -> anyhow::Result<()> {
        self.root.configure(
            theme,
            &FieldState {
                disabled: fixture.data.clone(),
                ..Default::default()
            },
            FieldProps::default(),
        );
        let own = InputState {
            disabled: fixture.own.clone(),
            ..InputState::new("")
        };
        input(&mut self.input, ctx, theme, &own, fixture, "input")?;
        button(&mut self.button, ctx, theme, fixture, false)?;
        self.span
            .height(px(32.))
            .semantic_role(SemanticRole::Button);
        let count = fixture.span.clone();
        self.span.on_activated(ctx, move |_| {
            count.set(count.get_val() + 1);
            Ok(())
        });
        fixture.record("span", self.span.as_mut());
        self.text
            .text("Span action".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .color(theme.tokens.get_val().foreground);
        input(
            &mut self.bound,
            ctx,
            theme,
            &self.root.context().text_state(""),
            fixture,
            "bound-input",
        )?;
        self.nested
            .root
            .configure(theme, &FieldState::default(), FieldProps::default());
        input(
            &mut self.nested.input,
            ctx,
            theme,
            &own,
            fixture,
            "nested-input",
        )?;
        button(&mut self.nested.button, ctx, theme, fixture, true)?;
        Ok(())
    }
}
#[component(hierarchy:root {outer},prepare:prepare)]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    outer: FieldSet,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new(String::new()))]
    text: State<String>,
}
impl Case {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column())
            .automation_id("field-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.outer
            .configure(theme, Some(&self.fixture.outer), GroupKind::Default);
        self.outer.width(px(320.));
        let (fixture, t) = (self.fixture.clone(), theme.clone());
        self.outer
            .content
            .handle()
            .push_with::<Controls, _>(move |controls, ctx| {
                controls.configure(ctx, &t, &fixture)?;
                Ok(())
            })?;
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let fixture = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("field.{op}"), op, move |_| {
                    fixture.apply(op)
                })
            })
            .collect::<Vec<_>>();
        let (fixture, text) = (self.fixture.clone(), self.text.clone());
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "field.read",
            "Read Field",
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
