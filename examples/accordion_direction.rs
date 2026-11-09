//! Independent native scene for the pinned Accordion's dir/context separation.
use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionContent, AccordionContentProps, AccordionEvents, AccordionItem,
        AccordionItemEvents, AccordionItemProps, AccordionOrientation, AccordionState,
        AccordionTrigger, AccordionTriggerProps,
    },
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider, DirectionReading, use_direction},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        errors::Result,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::{State, StateCell},
    },
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "support/capture.rs"]
mod capture;
#[path = "accordion_direction/scenario.rs"]
mod scenario;
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
struct Probe {
    #[child]
    root: Text,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(State::new(String::new()))]
    label: State<String>,
}
impl Probe {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.direction = Some(use_direction(ctx, self.root.as_ref())?);
        self.root
            .semantic_value(&self.label)
            .text(&self.label)
            .automation_id("context-probe")
            .height(px(20.0));
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let reading = self.direction.as_ref().unwrap();
        reading.prepare(ctx)?;
        self.label.set_if_changed(format!(
            "Context {}",
            if reading.source().get_val() == Direction::Rtl {
                "rtl"
            } else {
                "ltr"
            }
        ));
        Ok(())
    }
}
#[component(hierarchy:root {trigger panel})]
struct Disclosure {
    #[child]
    root: Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    panel: AccordionContent,
}
#[component(hierarchy:root {heading controls accordion {first second disabled} sibling status},initialize:initialize,prepare:prepare)]
struct Scene {
    #[child]
    root: DirectionProvider<Rect>,
    #[child]
    heading: Text,
    #[child]
    controls: DynChildren,
    #[child]
    accordion: Accordion,
    #[child]
    first: AccordionItem<Disclosure>,
    #[child]
    second: AccordionItem<Disclosure>,
    #[child]
    disabled: AccordionItem<Disclosure>,
    #[child]
    sibling: Text,
    #[child]
    status: Text,
    #[default(StateCell::new(Direction::Rtl))]
    context: StateCell<Direction>,
    #[default(AccordionState::new(vec!["first".into()]))]
    state: AccordionState,
    #[default(State::new(String::new()))]
    status_text: State<String>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.root.id())?;
        // The independent browser scene authors 14px/20px on its main element.
        ctx.provide_text_style(
            self.root.id(),
            gfx_ui::text::TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        self.root.configure(ctx, Some(&self.context))?;
        self.root
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Accordion direction".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM);
        self.controls
            .flex_direction(flex_row())
            .gap(px(8.0))
            .align_items(align_start())
            .automation_id("controls");
        let context = self.context.clone();
        let dir = self.state.dir.clone();
        let orientation = self.state.orientation.clone();
        for id in ["context", "override", "orientation"] {
            let context = context.clone();
            let dir = dir.clone();
            let orientation = orientation.clone();
            let theme = theme.clone();
            self.controls
                .handle()
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: match id {
                                "context" => "Context",
                                "override" => "Override",
                                _ => "Orientation",
                            },
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            match id {
                                "context" => context.set(if context.get_val() == Direction::Rtl {
                                    Direction::Ltr
                                } else {
                                    Direction::Rtl
                                }),
                                "override" => dir.set(match dir.get_val() {
                                    None => Some(LayoutDirection::Ltr),
                                    Some(LayoutDirection::Ltr) => Some(LayoutDirection::Rtl),
                                    Some(LayoutDirection::Rtl) => None,
                                }),
                                _ => orientation.set(
                                    if orientation.get_val() == AccordionOrientation::Vertical {
                                        AccordionOrientation::Horizontal
                                    } else {
                                        AccordionOrientation::Vertical
                                    },
                                ),
                            }
                            Ok(())
                        }),
                    )?;
                    button.automation_id(id);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        self.accordion
            .configure(ctx, &self.state, AccordionEvents::default())?;
        self.accordion.automation_id("accordion");
        for (item, id, label) in [
            (&mut self.first, "first", "First heading"),
            (&mut self.second, "second", "Second heading"),
            (&mut self.disabled, "disabled", "Disabled heading"),
        ] {
            let disabled = StateCell::new(id == "disabled");
            item.configure(
                ctx,
                &theme,
                &self.accordion.context(),
                AccordionItemProps {
                    value: Some(id),
                    disabled: Some(&disabled),
                },
                AccordionItemEvents::default(),
            )?;
            item.content
                .root
                .display(gfx_ui::lib::taffy::Display::Block);
            item.content.trigger.configure(
                ctx,
                &theme,
                &item.context(),
                AccordionTriggerProps {
                    label,
                    ..Default::default()
                },
            )?;
            item.content
                .trigger
                .button_mut()
                .automation_id(format!("trigger-{id}"));
            item.content.panel.automation_id(format!("panel-{id}"));
            let body_theme = theme.clone();
            item.content.panel.configure::<DynChildren, _>(
                ctx,
                &theme,
                &item.context(),
                AccordionContentProps::default(),
                move |body, _| {
                    body.display(flex())
                        .flex_direction(flex_column())
                        .gap(px(8.0))
                        .width(pct(100.0));
                    body.handle()
                        .push_with::<Text, _>(|text, _| {
                            text.text("Panel follows inline direction.".to_owned())
                                .height(px(20.0));
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    let theme = body_theme.clone();
                    body.handle()
                        .push_with::<DynChildren, _>(move |row, ctx| {
                            use gfx_ui_shadcn::layout_direction::use_layout_direction;
                            let reading = use_layout_direction(ctx, row.as_ref())?;
                            let flow = reading.source();
                            // Retain the producer in a native owner callback, matching a caller-authored div.
                            let direction = gfx_ui::var::DerivedCell::computed_eq(
                                [flow.dependency()],
                                move || flow.get_val().unwrap_or_default(),
                            );
                            row.layout_direction(&direction)
                                .flex_direction(flex_row())
                                .gap(px(8.0))
                                .height(px(24.0))
                                .automation_id("flow");
                            ctx.on_unmount(row.id(), move |_| {
                                drop((reading, direction));
                                Ok(())
                            })?;
                            for (name, color) in [
                                ("alpha", theme.tokens.get_val().muted),
                                ("beta", theme.tokens.get_val().accent),
                            ] {
                                row.handle()
                                    .push_with::<Rect, _>(move |rect, _| {
                                        rect.automation_id(name)
                                            .width(px(72.0))
                                            .height(px(24.0))
                                            .flex_shrink(0.0)
                                            .color(color);
                                        Ok(())
                                    })
                                    .map_err(anyhow::Error::from)?;
                            }
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    body.handle()
                        .push_with::<Probe, _>(|_, _| Ok(()))
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                },
            )?;
        }
        self.sibling
            .text("Provider alone keeps this layout LTR.".to_owned())
            .height(px(20.0))
            .automation_id("sibling");
        self.status
            .semantic_value(&self.status_text)
            .text(&self.status_text)
            .height(px(20.0))
            .color(theme.tokens.get_val().muted_foreground)
            .automation_id("status");
        Ok(())
    }
    fn prepare(&mut self, _: &mut BuildContext) -> Result<()> {
        self.status_text.set_if_changed(format!(
            "{} / {} / {}",
            if self.context.get_val() == Direction::Rtl {
                "rtl"
            } else {
                "ltr"
            },
            match self.state.dir.get_val() {
                None => "auto",
                Some(LayoutDirection::Ltr) => "ltr",
                Some(LayoutDirection::Rtl) => "rtl",
            },
            if self.state.orientation.get_val() == AccordionOrientation::Horizontal {
                "horizontal"
            } else {
                "vertical"
            }
        ));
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
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Accordion direction".into(),
        width: 640,
        height: 620,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(1, scenario::acceptance());
    }
    AppRunner::new(Demo { window }).run(())
}
