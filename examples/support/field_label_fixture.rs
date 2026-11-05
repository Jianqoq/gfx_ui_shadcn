//! Retained FieldLabel composition with real native controls and association.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    field::{
        Field, FieldContent, FieldContext, FieldLabel, FieldLabelProps, FieldProps, FieldSet,
        FieldState, GroupKind, LabelPlacement,
    },
    gfx_ui::{
        build::{BuildContext, InteractionHandle, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    input::{Input, InputProps, InputState},
    label::LabelLink,
    theme::Theme,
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
type Readings = Rc<RefCell<Vec<(String, InteractionHandle)>>>;
#[derive(Clone, Default)]
pub struct Fixture {
    pub data: StateCell<bool>,
    pub own: StateCell<bool>,
    pub outer: StateCell<bool>,
    pub presses: StateCell<u32>,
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
            _ => anyhow::bail!("Unknown FieldLabel operation {op}"),
        };
        Ok(())
    }
    fn record(&self, name: &str, widget: &mut impl Widget) {
        widget.automation_id(name);
        self.controls
            .borrow_mut()
            .push((name.to_owned(), widget.interaction_handle()));
    }
    pub fn read(&self) -> Value {
        let controls = self.controls.borrow();
        json!({"state":{"data":self.data.get_val(),"own":self.own.get_val(),"outer":self.outer.get_val()},"presses":self.presses.get_val(),
 "controls":(["target","embedded","after","bound"].into_iter().filter_map(|name|controls.iter().find(|(id,_)|id==name).map(|(_,handle)|json!({"name":name,"disabled":!handle.is_enabled()}))).collect::<Vec<_>>())})
    }
    fn context(&self) -> FieldContext {
        FieldContext {
            disabled: self.data.clone(),
            ..Default::default()
        }
    }
}
fn field(field: &mut Field, theme: &Theme, fixture: &Fixture, wrapped: bool) {
    field.configure(
        theme,
        &FieldState {
            disabled: fixture.data.clone(),
            ..Default::default()
        },
        FieldProps {
            inside_label: wrapped,
            ..Default::default()
        },
    );
}
fn input(
    input: &mut Box<Input>,
    ctx: &mut BuildContext,
    theme: &Theme,
    fixture: &Fixture,
    link: &LabelLink,
    name: &str,
) -> anyhow::Result<()> {
    input.configure(
        ctx,
        theme,
        &InputState {
            disabled: if name == "bound" {
                fixture.data.clone()
            } else {
                fixture.own.clone()
            },
            ..InputState::new("")
        },
        InputProps {
            accessible_name: name,
            ..Default::default()
        },
        Default::default(),
    )?;
    fixture.record(name, input.as_mut());
    link.connect_text_input(ctx, input.as_mut())?;
    Ok(())
}
fn button(
    button: &mut Box<Button>,
    ctx: &mut BuildContext,
    theme: &Theme,
    fixture: &Fixture,
    link: &LabelLink,
) -> anyhow::Result<()> {
    let count = fixture.presses.clone();
    button.configure(
        ctx,
        theme,
        ButtonProps {
            label: "Embedded action",
            disabled: Some(&fixture.own),
            ..Default::default()
        },
        ButtonEvents::new(move |_| {
            count.set(count.get_val() + 1);
            Ok(())
        }),
    )?;
    fixture.record("embedded", button.as_mut());
    link.connect(ctx, button.as_mut())?;
    Ok(())
}
fn label(
    label: &mut FieldLabel,
    ctx: &mut BuildContext,
    theme: &Theme,
    fixture: &Fixture,
    placement: LabelPlacement,
    target: Option<gfx_ui_shadcn::gfx_ui::ids::ElementId>,
) -> anyhow::Result<()> {
    label.configure(
        ctx,
        theme,
        &fixture.context(),
        FieldLabelProps {
            text: "Action label",
            target,
            placement,
            has_custom_content: true,
            ..Default::default()
        },
    )?;
    label.root.automation_id("label");
    label.text.automation_id("caption");
    Ok(())
}
fn embedded(label: &FieldLabel, theme: &Theme, fixture: &Fixture) -> anyhow::Result<()> {
    let (t, f, link) = (theme.clone(), fixture.clone(), label.link());
    label
        .content
        .handle()
        .push_with::<Button, _>(move |value, ctx| {
            button(value, ctx, &t, &f, &link)?;
            Ok(())
        })?;
    Ok(())
}
#[component(hierarchy:root{target label after bound})]
struct Direct {
    #[child]
    root: Field,
    #[child]
    target: Input,
    #[child]
    label: FieldLabel,
    #[child]
    after: Input,
    #[child]
    bound: Input,
}
#[component(hierarchy:root{target content{label} after bound})]
struct Content {
    #[child]
    root: Field,
    #[child]
    target: Input,
    #[child]
    content: FieldContent,
    #[child]
    label: FieldLabel,
    #[child]
    after: Input,
    #[child]
    bound: Input,
}
macro_rules! configure_plain {
    ($view:expr,$ctx:expr,$theme:expr,$fixture:expr,$placement:expr) => {{
        field(&mut $view.root, $theme, $fixture, false);
        label(
            &mut $view.label,
            $ctx,
            $theme,
            $fixture,
            $placement,
            Some($view.target.id()),
        )?;
        let link = $view.label.link();
        input(&mut $view.target, $ctx, $theme, $fixture, &link, "target")?;
        input(&mut $view.after, $ctx, $theme, $fixture, &link, "after")?;
        input(&mut $view.bound, $ctx, $theme, $fixture, &link, "bound")?;
        embedded(&$view.label, $theme, $fixture)?;
    }};
}
#[component(hierarchy:root{target embedded after bound})]
struct Body {
    #[child]
    root: Field,
    #[child]
    target: Input,
    #[child]
    embedded: Button,
    #[child]
    after: Input,
    #[child]
    bound: Input,
}
#[component(hierarchy:root)]
struct Wrapped {
    #[child]
    root: FieldLabel,
}
impl Wrapped {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
    ) -> anyhow::Result<()> {
        label(
            &mut self.root,
            ctx,
            theme,
            fixture,
            LabelPlacement::WrappedField,
            None,
        )?;
        let (t, f, link) = (theme.clone(), fixture.clone(), self.root.link());
        self.root
            .content
            .handle()
            .push_with::<Body, _>(move |body, ctx| {
                field(&mut body.root, &t, &f, true);
                input(&mut body.target, ctx, &t, &f, &link, "target")?;
                button(&mut body.embedded, ctx, &t, &f, &link)?;
                input(&mut body.after, ctx, &t, &f, &link, "after")?;
                input(&mut body.bound, ctx, &t, &f, &link, "bound")?;
                Ok(())
            })?;
        Ok(())
    }
}
#[component(hierarchy:root{outer},prepare:prepare)]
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
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        name: &str,
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column())
            .automation_id("field-label-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.outer
            .configure(theme, Some(&self.fixture.outer), GroupKind::Default);
        self.outer.width(px(320.));
        let (t, f) = (theme.clone(), self.fixture.clone());
        match name {
            "direct" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<Direct, _>(move |view, ctx| {
                        configure_plain!(view, ctx, &t, &f, LabelPlacement::Direct);
                        Ok(())
                    })?;
            }
            "content" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<Content, _>(move |view, ctx| {
                        view.content.configure(&t);
                        configure_plain!(view, ctx, &t, &f, LabelPlacement::Content);
                        Ok(())
                    })?;
            }
            "wrapped" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<Wrapped, _>(move |view, ctx| {
                        view.configure(ctx, &t, &f)?;
                        Ok(())
                    })?;
            }
            _ => anyhow::bail!("Unknown FieldLabel placement {name}"),
        }
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let f = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("field-label.{op}"), op, move |_| {
                    f.apply(op)
                })
            })
            .collect::<Vec<_>>();
        let (f, text) = (self.fixture.clone(), self.text.clone());
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "field-label.read",
            "Read FieldLabel",
            move |_| {
                text.set_if_changed(f.read().to_string());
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
