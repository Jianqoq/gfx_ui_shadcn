//! Shared actual portal widgets, independent native scopes and retained logical direction.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{CheckableContext, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    dialog::DialogPortal,
    direction::{Direction, DirectionProvider, DirectionReading, use_direction},
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    hover_card::{HoverCardContent, HoverCardContentProps},
    input::{Input, InputProps, InputState},
    popover::{AnchorRect, PopoverContent, PopoverContentProps},
    theme::{FONT_FAMILY, Theme},
    tooltip::{TooltipContent, TooltipContentProps},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub const OPERATIONS: [&str; 10] = [
    "initial",
    "host-enabled",
    "local-disabled",
    "own-disabled",
    "host-disabled",
    "own-enabled",
    "direction-ltr",
    "local-enabled",
    "direction-rtl",
    "restored",
];
pub struct Reading {
    pub name: String,
    pub disabled: Box<dyn Fn() -> bool>,
}
type DirectionReadings = Rc<RefCell<Vec<(String, StateCell<Direction>)>>>;
#[derive(Clone)]
pub struct Fixture {
    pub host: StateCell<bool>,
    pub local: StateCell<bool>,
    pub own: StateCell<bool>,
    pub direction: StateCell<Direction>,
    pub span: StateCell<u32>,
    pub portal: StateCell<u32>,
    pub checkbox: CheckableState,
    pub controls: Rc<RefCell<Vec<Reading>>>,
    pub directions: DirectionReadings,
    checkbox_context: Rc<RefCell<Option<CheckableContext>>>,
}
impl Default for Fixture {
    fn default() -> Self {
        Self {
            host: StateCell::new(true),
            local: StateCell::new(false),
            own: StateCell::new(false),
            direction: StateCell::new(Direction::Rtl),
            span: StateCell::new(0),
            portal: StateCell::new(0),
            checkbox: CheckableState::default(),
            controls: Default::default(),
            directions: Default::default(),
            checkbox_context: Default::default(),
        }
    }
}
impl Fixture {
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "host-enabled" => self.host.set(false),
            "local-disabled" => self.local.set(true),
            "own-disabled" => self.own.set(true),
            "host-disabled" => self.host.set(true),
            "own-enabled" => self.own.set(false),
            "direction-ltr" => self.direction.set(Direction::Ltr),
            "local-enabled" => self.local.set(false),
            "direction-rtl" => self.direction.set(Direction::Rtl),
            "restored" => {
                self.host.set(true);
                self.local.set(false);
                self.own.set(false);
                self.direction.set(Direction::Rtl);
            }
            _ => anyhow::bail!("Unknown portal/FieldSet operation: {op}"),
        }
        Ok(())
    }
    pub fn read(&self) -> anyhow::Result<Value> {
        let directions = self
            .directions
            .borrow()
            .iter()
            .map(|(name, source)| (name.clone(), json!(direction(source.get_val()))))
            .collect::<serde_json::Map<_, _>>();
        let input_disabled = self
            .checkbox_context
            .borrow()
            .as_ref()
            .map(|c| c.snapshot().map(|v| v.input_disabled))
            .transpose()?
            .unwrap_or(false);
        Ok(
            json!({"state":{"host":self.host.get_val(),"local":self.local.get_val(),"own":self.own.get_val(),"direction":direction(self.direction.get_val())},
            "span":self.span.get_val(),"portal":self.portal.get_val(),"checked":self.checkbox.checked.get_val(),"directions":directions,"checkboxInputDisabled":input_disabled,
            "controls":self.controls.borrow().iter().map(|r|json!({"name":r.name,"disabled":(r.disabled)()})).collect::<Vec<_>>()}),
        )
    }
}
fn direction(value: Direction) -> &'static str {
    match value {
        Direction::Ltr => "ltr",
        Direction::Rtl => "rtl",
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
#[component(hierarchy:root {direction button input},initialize:initialize,prepare:prepare)]
struct Pair {
    #[child]
    root: Rect,
    #[child]
    direction: Text,
    #[child]
    button: Button,
    #[child]
    input: Input,
    #[default(None)]
    reading: Option<DirectionReading>,
    #[default(None)]
    rendered: Option<Direction>,
}
impl Pair {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.reading = Some(use_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let reading = self.reading.as_ref().unwrap();
        reading.prepare(ctx)?;
        let value = reading.source().get_val();
        if self.rendered != Some(value) {
            self.direction.text(direction(value).to_owned());
            self.rendered = Some(value);
        }
        Ok(())
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
        name: &str,
    ) -> anyhow::Result<()> {
        self.root
            .width(px(220.))
            .flex_direction(flex_column())
            .gap(px(8.));
        self.direction
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .color(theme.tokens.get_val().foreground);
        fixture
            .directions
            .borrow_mut()
            .push((name.to_owned(), self.reading.as_ref().unwrap().source()));
        let count = fixture.portal.clone();
        self.button.configure(
            ctx,
            theme,
            ButtonProps {
                label: &format!("{name} action"),
                disabled: Some(&fixture.own),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                count.set(count.get_val() + 1);
                Ok(())
            }),
        )?;
        let state = InputState {
            disabled: fixture.own.clone(),
            ..InputState::new("Alpha")
        };
        self.input.configure(
            ctx,
            theme,
            &state,
            InputProps {
                accessible_name: &format!("{name} input"),
                ..Default::default()
            },
            Default::default(),
        )?;
        record(fixture, format!("{name}-button"), self.button.root.as_mut());
        record(fixture, format!("{name}-input"), self.input.root.as_mut());
        Ok(())
    }
}
fn pair(
    parent: &DynChildren,
    theme: Theme,
    fixture: Fixture,
    name: &'static str,
) -> anyhow::Result<()> {
    parent.handle().push_with::<Pair, _>(move |pair, ctx| {
        pair.configure(ctx, &theme, &fixture, name)?;
        Ok(())
    })?;
    Ok(())
}
#[component(hierarchy:root {pair span {label} checkbox})]
struct Outside {
    #[child]
    root: Rect,
    #[child]
    pair: Pair,
    #[child]
    span: Rect,
    #[child]
    label: Text,
    #[child]
    checkbox: Checkbox,
}
impl Outside {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
    ) -> anyhow::Result<()> {
        self.root
            .width(px(220.))
            .flex_direction(flex_column())
            .gap(px(16.));
        self.pair.configure(ctx, theme, fixture, "outside")?;
        self.span
            .width(px(220.))
            .height(px(24.))
            .semantic_role(SemanticRole::Button)
            .accessible_name("Span action")
            .activation_keys(gfx_ui_shadcn::gfx_ui::interaction::ActivationKeys::EnterAndSpace);
        self.label
            .text("Span action".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .color(theme.tokens.get_val().foreground);
        let count = fixture.span.clone();
        self.span.on_activated(ctx, move |_| {
            count.set(count.get_val() + 1);
            Ok(())
        });
        self.checkbox.configure(
            ctx,
            theme,
            &fixture.checkbox,
            CheckboxProps {
                accessible_name: "Outside checkbox",
                ..Default::default()
            },
            Default::default(),
        )?;
        *fixture.checkbox_context.borrow_mut() = Some(self.checkbox.context());
        record(fixture, "outside-span".to_owned(), self.span.as_mut());
        record(
            fixture,
            "outside-checkbox".to_owned(),
            self.checkbox.root.as_mut(),
        );
        Ok(())
    }
}
#[component(hierarchy:root {plain local})]
pub struct Body {
    #[child]
    pub root: Rect,
    #[child]
    plain: Pair,
    #[child]
    local: FieldSet,
}
impl Body {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
    ) -> anyhow::Result<()> {
        self.root
            .width(px(236.))
            .height(gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::auto())
            .pad(px(8.))
            .gap(px(12.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column());
        self.plain.configure(ctx, theme, fixture, "plain")?;
        self.local
            .configure(theme, Some(&fixture.local), GroupKind::Default);
        self.local.legend.configure(
            theme,
            FieldTextProps {
                custom: true,
                ..Default::default()
            },
            LegendVariant::Legend,
        );
        pair(
            self.local.legend.content.as_ref(),
            theme.clone(),
            fixture.clone(),
            "legend",
        )?;
        pair(
            self.local.content.as_ref(),
            theme.clone(),
            fixture.clone(),
            "body",
        )?;
        Ok(())
    }
}
#[component(hierarchy:root {provider {outer}},prepare:prepare)]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    provider: DirectionProvider<Rect>,
    #[child]
    pub outer: FieldSet,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new("{}".to_owned()))]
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
            .automation_id("portal-case")
            .semantic_value(&self.text);
        theme.provide_text_style(ctx, self.id())?;
        self.provider
            .configure(ctx, Some(&self.fixture.direction))?;
        self.provider
            .root
            .width(pct(100.))
            .flex_direction(flex_column());
        self.outer
            .configure(theme, Some(&self.fixture.host), GroupKind::Default);
        let fixture = self.fixture.clone();
        let t = theme.clone();
        self.outer
            .content
            .handle()
            .push_with::<Outside, _>(move |view, ctx| {
                view.configure(ctx, &t, &fixture)?;
                Ok(())
            })?;
        let fixture = self.fixture.clone();
        let t = theme.clone();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 420.,
            y: 32.,
            width: 60.,
            height: 32.,
        }));
        let viewport = StateCell::new((700., 820.));
        match name {
            "dialog" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<DialogPortal<Body>, _>(move |portal, ctx| {
                        portal.configure_viewport(Some(&viewport));
                        portal.content.configure(ctx, &t, &fixture)?;
                        portal
                            .content
                            .root
                            .position(absolute())
                            .inset_left(px(320.))
                            .inset_top(px(72.));
                        Ok(())
                    })?;
            }
            "popover" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<PopoverContent<Body>, _>(move |portal, ctx| {
                        portal.configure(
                            ctx,
                            &t,
                            PopoverContentProps {
                                viewport: Some(&viewport),
                                ..PopoverContentProps::new(&anchor)
                            },
                        )?;
                        portal.body_mut().configure(ctx, &t, &fixture)?;
                        Ok(())
                    })?;
            }
            "hover-card" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<HoverCardContent<Body>, _>(move |portal, ctx| {
                        portal.configure(
                            ctx,
                            &t,
                            HoverCardContentProps {
                                viewport: Some(&viewport),
                                ..HoverCardContentProps::new(&anchor)
                            },
                        )?;
                        portal.body_mut().configure(ctx, &t, &fixture)?;
                        Ok(())
                    })?;
            }
            "tooltip" => {
                self.outer
                    .content
                    .handle()
                    .push_with::<TooltipContent<Body>, _>(move |portal, ctx| {
                        let mut props = TooltipContentProps::new(&anchor);
                        props.viewport = Some(&viewport);
                        props.position.side = gfx_ui_shadcn::tooltip::Side::Bottom;
                        portal.configure(ctx, &t, props)?;
                        portal.body_mut().configure(ctx, &t, &fixture)?;
                        Ok(())
                    })?;
            }
            _ => anyhow::bail!("Unknown portal: {name}"),
        }
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let fixture = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("portal.{op}"), op, move |_| {
                    fixture.apply(op)
                })
            })
            .collect::<Vec<_>>();
        let fixture = self.fixture.clone();
        let text = self.text.clone();
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "portal.read",
            "Read actual scopes",
            move |_| {
                text.set_if_changed(fixture.read()?.to_string());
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
        self.text.set_if_changed(self.fixture.read()?.to_string());
        Ok(())
    }
}
