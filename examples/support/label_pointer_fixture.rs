//! Actual Label descendants and physical portal for pointer-only inheritance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    dialog::DialogPortal,
    gfx_ui::{
        build::{BuildContext, InteractionHandle, Widget},
        elements::Rect,
        input::CursorIcon,
        interaction::PointerEvents,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    input::{Input, InputProps, InputState},
    label::{Label, LabelLink, LabelProps},
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub const OPERATIONS: [&str; 9] = [
    "initial",
    "group-enabled",
    "peer-disabled",
    "own-disabled",
    "group-disabled",
    "own-enabled",
    "override-inherit",
    "override-auto",
    "restored",
];
type Readings = Rc<RefCell<Vec<(String, InteractionHandle)>>>;
#[derive(Clone)]
pub struct Fixture {
    pub group: StateCell<bool>,
    pub peer: StateCell<bool>,
    pub own: StateCell<bool>,
    pub overrides: StateCell<bool>,
    presses: StateCell<[u32; 4]>,
    cursor: StateCell<CursorIcon>,
    controls: Readings,
}
impl Default for Fixture {
    fn default() -> Self {
        Self {
            group: StateCell::new(true),
            peer: StateCell::new(false),
            own: StateCell::new(false),
            overrides: StateCell::new(true),
            presses: StateCell::new([0; 4]),
            cursor: StateCell::new(CursorIcon::Default),
            controls: Default::default(),
        }
    }
}
impl Fixture {
    pub fn apply(&self, op: &str) -> anyhow::Result<()> {
        match op {
            "initial" => {}
            "group-enabled" => self.group.set(false),
            "peer-disabled" => self.peer.set(true),
            "own-disabled" => self.own.set(true),
            "group-disabled" => self.group.set(true),
            "own-enabled" => self.own.set(false),
            "override-inherit" => self.overrides.set(false),
            "override-auto" => self.overrides.set(true),
            "restored" => {
                self.group.set(true);
                self.peer.set(false);
                self.own.set(false);
                self.overrides.set(true);
            }
            _ => anyhow::bail!("Unknown Label operation {op}"),
        }
        if let Some((_, handle)) = self
            .controls
            .borrow()
            .iter()
            .find(|(name, _)| name == "override")
        {
            handle.set_pointer_events(if self.overrides.get_val() {
                PointerEvents::Auto
            } else {
                PointerEvents::Inherit
            });
        }
        Ok(())
    }
    fn record(&self, name: &str, widget: &mut impl Widget) {
        widget.automation_id(name);
        self.controls
            .borrow_mut()
            .push((name.to_owned(), widget.interaction_handle()));
    }
    pub fn read(&self) -> Value {
        let readers = self.controls.borrow();
        let counts = self.presses.get_val();
        let controls = [
            "target",
            "plain",
            "override",
            "portal",
            "peer-input",
            "peer",
        ]
        .into_iter()
        .filter_map(|name| {
            readers
                .iter()
                .find(|(id, _)| id == name)
                .map(|(_, handle)| json!({"name":name,"disabled":!handle.is_enabled()}))
        })
        .collect::<Vec<_>>();
        json!({"cursor":format!("{:?}",self.cursor.get_val()),"state":{"group":self.group.get_val(),"peer":self.peer.get_val(),"own":self.own.get_val(),"override":self.overrides.get_val()},"presses":{"plain":counts[0],"override":counts[1],"peer":counts[2],"portal":counts[3]},"controls":controls})
    }
}
fn input(
    input: &mut Box<Input>,
    ctx: &mut BuildContext,
    theme: &Theme,
    fixture: &Fixture,
    name: &str,
) -> anyhow::Result<()> {
    input.configure(
        ctx,
        theme,
        &InputState {
            disabled: if name == "peer-input" {
                fixture.peer.clone()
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
    Ok(())
}
fn button(
    button: &mut Box<Button>,
    ctx: &mut BuildContext,
    theme: &Theme,
    fixture: &Fixture,
    name: &str,
    index: usize,
) -> anyhow::Result<()> {
    let counts = fixture.presses.clone();
    button.configure(
        ctx,
        theme,
        ButtonProps {
            label: match name {
                "plain" => "Plain action",
                "override" => "Pointer override",
                "peer" => "Peer action",
                _ => "Portal action",
            },
            disabled: Some(&fixture.own),
            ..Default::default()
        },
        ButtonEvents::new(move |_| {
            let mut n = counts.get_val();
            n[index] += 1;
            counts.set(n);
            Ok(())
        }),
    )?;
    fixture.record(name, button.as_mut());
    if name == "override" {
        button.set_pointer_events(PointerEvents::Auto);
    }
    Ok(())
}
fn swatch(rect: &mut Rect, name: &str) {
    rect.width(px(16.))
        .height(px(16.))
        .flex_shrink(0.)
        .color(gfx_ui_shadcn::gfx_ui::Color::BLACK)
        .automation_id(name);
}
#[component(hierarchy:root{swatch button})]
struct Popup {
    #[child]
    root: Rect,
    #[child]
    swatch: Rect,
    #[child]
    button: Button,
}
impl Popup {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
        link: &LabelLink,
    ) -> anyhow::Result<()> {
        self.root
            .position(absolute())
            .inset_left(px(420.))
            .inset_top(px(72.))
            .width(px(220.))
            .height(gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::auto())
            .flex_direction(flex_column())
            .gap(px(8.));
        swatch(&mut self.swatch, "portal-swatch");
        button(&mut self.button, ctx, theme, fixture, "portal", 3)?;
        link.connect(ctx, self.button.as_mut())?;
        Ok(())
    }
}
#[component(hierarchy:root{target group{label} peer_row{peer_input peer_label}},prepare:prepare)]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    target: Input,
    #[child]
    group: Rect,
    #[child]
    label: Label,
    #[child]
    peer_row: Rect,
    #[child]
    peer_input: Input,
    #[child]
    peer_label: Label,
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
            .gap(px(20.))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background)
            .automation_id("label-pointer-case")
            .semantic_value(&self.text);
        self.root.cursor_icon(CursorIcon::Crosshair);
        theme.provide_text_style(ctx, self.id())?;
        input(&mut self.target, ctx, theme, &self.fixture, "target")?;
        self.target.width(px(320.));
        self.group.width(px(320.)).flex_direction(flex_column());
        self.label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Group label",
                target: Some(self.target.id()),
                group_disabled: Some(&self.fixture.group),
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.label.text.automation_id("caption");
        self.label.width(pct(100.)).flex_direction(flex_column());
        self.label
            .surface
            .flex_direction(flex_column())
            .align_items(align_stretch());
        self.label
            .content
            .width(pct(100.))
            .flex_direction(flex_column())
            .align_items(align_stretch());
        self.label
            .link()
            .connect_text_input(ctx, self.target.as_mut())?;
        self.label
            .content
            .handle()
            .push_with::<Rect, _>(|rect, _| {
                swatch(rect, "group-swatch");
                Ok(())
            })?;
        for (name, index) in [("plain", 0), ("override", 1)] {
            let (t, f, link) = (theme.clone(), self.fixture.clone(), self.label.link());
            self.label
                .content
                .handle()
                .push_with::<Button, _>(move |value, ctx| {
                    button(value, ctx, &t, &f, name, index)?;
                    link.connect(ctx, value.as_mut())?;
                    Ok(())
                })?;
        }
        let (t, f, link) = (theme.clone(), self.fixture.clone(), self.label.link());
        self.label
            .content
            .handle()
            .push_with::<DialogPortal<Popup>, _>(move |portal, ctx| {
                portal.configure_viewport(Some(&StateCell::new((700., 600.))));
                portal.content.configure(ctx, &t, &f, &link)?;
                Ok(())
            })?;
        self.peer_row
            .width(px(320.))
            .flex_direction(flex_column())
            .gap(px(8.));
        input(
            &mut self.peer_input,
            ctx,
            theme,
            &self.fixture,
            "peer-input",
        )?;
        self.peer_label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Peer label",
                peer_disabled: Some(&self.fixture.peer),
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.peer_label.text.automation_id("peer-caption");
        let (t, f, link) = (theme.clone(), self.fixture.clone(), self.peer_label.link());
        self.peer_label
            .content
            .handle()
            .push_with::<Button, _>(move |value, ctx| {
                button(value, ctx, &t, &f, "peer", 2)?;
                link.connect(ctx, value.as_mut())?;
                Ok(())
            })?;
        let mut commands = OPERATIONS
            .into_iter()
            .map(|op| {
                let f = self.fixture.clone();
                gfx_ui_shadcn::gfx_ui::Command::new(format!("label-pointer.{op}"), op, move |_| {
                    f.apply(op)
                })
            })
            .collect::<Vec<_>>();
        let (f, text) = (self.fixture.clone(), self.text.clone());
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "label-pointer.read",
            "Read Label",
            move |event| {
                f.cursor.set(event.scene.get_current_cursor());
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
