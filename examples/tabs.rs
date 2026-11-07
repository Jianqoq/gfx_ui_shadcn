//! Real native input and captures for the same pinned Base Tabs scene.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    style::Style,
    tabs::*,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, rc::Rc};
#[path = "support/tabs_acceptance.rs"]
mod acceptance;
#[path = "support/capture.rs"]
mod capture;
#[path = "support/tabs_fixture.rs"]
mod fixture;
fn env(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.into())
}
fn state() -> TabsState<String> {
    match env("SHADCN_KIND", "manual").as_str() {
        "implicit" | "all-disabled" => TabsState::automatic(),
        "controlled" => TabsState::controlled(State::new(Some("account".into()))),
        "explicit-disabled" => TabsState::new(Some("locked".into())),
        "null" => TabsState::new(None),
        _ => TabsState::new(Some("account".into())),
    }
}
#[component(hierarchy:root {heading first second actions {disable remove}},initialize:initialize)]
struct Scene {
    #[child]
    root: DirectionProvider<Rect>,
    #[child]
    heading: Text,
    #[child]
    first: fixture::Group,
    #[child]
    second: fixture::Group,
    #[child]
    actions: Rect,
    #[child]
    disable: Button,
    #[child]
    remove: Button,
    #[default(State::new(Vec::new()))]
    events: State<Vec<serde_json::Value>>,
    #[default(None)]
    events_text: Option<gfx_ui::var::Derived<String>>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(
            if env("SHADCN_MODE", "light") == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if env("SHADCN_STYLE", "nova") == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        let rtl = env("SHADCN_RTL", "0") == "1";
        self.root.configure(
            ctx,
            Some(&StateCell::new(if rtl {
                Direction::Rtl
            } else {
                Direction::Ltr
            })),
        )?;
        self.root.root.color(
            theme
                .tokens
                .map_state(|t| gfx_ui::Brush::Solid(t.background)),
        );
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start());
        ctx.provide_text_style(
            self.root.id(),
            theme.tokens.map_state(|t| TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                color: Some(gfx_ui::Brush::Solid(t.foreground)),
                ..Default::default()
            }),
        )?;
        self.heading
            .text("Tabs".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight(500));
        let vertical = env("SHADCN_ORIENTATION", "horizontal") == "vertical";
        let disabled = StateCell::new(false);
        for (group, name, variant) in [
            (&mut self.first, "default", TabsVariant::Default),
            (&mut self.second, "line", TabsVariant::Line),
        ] {
            let state = state();
            state.orientation.set(if vertical {
                TabsOrientation::Vertical
            } else {
                TabsOrientation::Horizontal
            });
            let list = TabsListState {
                variant: StateCell::new(variant),
                activate_on_focus: StateCell::new(env("SHADCN_KIND", "manual") == "auto"),
                ..Default::default()
            };
            let events = self.events.clone();
            let veto = env("SHADCN_KIND", "manual") == "veto";
            group.configure(ctx,&theme,&state,&list,TabsEvents::new(move |value,e|{let reason=match e.reason{TabsChangeReason::None=>"none",TabsChangeReason::Initial=>"initial",TabsChangeReason::Disabled=>"disabled",TabsChangeReason::Missing=>"missing"};let direction=match e.activation_direction{TabsActivationDirection::None=>"none",TabsActivationDirection::Left=>"left",TabsActivationDirection::Right=>"right",TabsActivationDirection::Up=>"up",TabsActivationDirection::Down=>"down"};events.update(|events|events.push(serde_json::json!({"name":name,"value":value,"reason":reason,"direction":direction})));if veto{e.cancel();}Ok(())}),fixture::GroupProps{disabled:&disabled,prefix:name,keep_mounted:false,all_disabled:env("SHADCN_KIND","manual")=="all-disabled"})?;
            if rtl {
                if vertical {
                    group
                        .root
                        .flex_direction(gfx_ui::lib::taffy::FlexDirection::RowReverse);
                } else {
                    group
                        .list
                        .flex_direction(gfx_ui::lib::taffy::FlexDirection::RowReverse)
                        .align_self(Some(align_end()));
                }
            }
        }
        self.actions.flex_direction(flex_row()).gap(px(8.0));
        let flag = disabled.clone();
        self.disable.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle availability",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                flag.set(!flag.get_val());
                Ok(())
            }),
        )?;
        self.disable.automation_id("disable");
        let first = (self.first.list.root.handle(), self.first.password.unwrap());
        let second = (
            self.second.list.root.handle(),
            self.second.password.unwrap(),
        );
        let removed = Rc::new(Cell::new(false));
        self.remove.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Remove Password",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                if !removed.replace(true) {
                    first.0.remove(first.1)?;
                    second.0.remove(second.1)?;
                }
                Ok(())
            }),
        )?;
        self.remove.automation_id("remove");
        let events = self.events.clone();
        // SemanticValue observes the computed source. Retain its producer with the scene.
        self.events_text = Some(gfx_ui::var::Derived::computed_eq(
            [events.dependency()],
            move || serde_json::to_string(&*events.get_ref()).unwrap(),
        ));
        self.root.semantic_value(self.events_text.as_ref().unwrap());
        self.root.automation_id("events");
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native Base Tabs".into(),
        width: 640,
        height: 520,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    let window = acceptance::configure(window)?;
    AppRunner::new(Demo { window }).run(())
}
