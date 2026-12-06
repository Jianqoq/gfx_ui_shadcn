//! Authored native Collapsible cases; no component behavior is implemented in this fixture.
#[path = "collapsible_width.rs"]
pub mod width;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    collapsible::{
        Collapsible, CollapsibleContent, CollapsibleContentProps, CollapsibleEvents,
        CollapsibleState, CollapsibleTrigger, CollapsibleTriggerProps,
    },
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        props::BorderWidths,
        text::{TextStyle, TextWeight},
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};
#[derive(Clone, Default)]
pub struct Story {
    pub mounts: Arc<Mutex<HashMap<String, Arc<AtomicU32>>>>,
    pub events: Arc<Mutex<Vec<serde_json::Value>>>,
}
pub fn cases() -> serde_json::Value {
    serde_json::from_str(include_str!("../../tests/fixtures/collapsible-cases.json")).unwrap()
}
#[component(hierarchy:root {increment counter})]
struct Counter {
    #[child]
    root: Rect,
    #[child]
    increment: Button,
    #[child]
    counter: Text,
    #[default(State::new("0".to_owned()))]
    value: State<String>,
}
impl Counter {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .automation_id(format!("{id}-body"))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        let value = self.value.clone();
        self.increment.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Increment",
                size: ButtonSize::Sm,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = value.get_ref().parse::<u32>().unwrap() + 1;
                value.set(next.to_string());
                Ok(())
            }),
        )?;
        self.increment.automation_id(format!("{id}-increment"));
        self.counter
            .automation_id(format!("{id}-counter"))
            .text(&self.value)
            .accessible_name(&self.value);
        Ok(())
    }
}
#[component(hierarchy:root {trigger panel})]
struct Case {
    #[child]
    root: Collapsible,
    #[child]
    trigger: CollapsibleTrigger,
    #[child]
    panel: CollapsibleContent,
}
impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
        cfg: &serde_json::Value,
        story: &Story,
    ) -> gfx_ui::errors::Result<()> {
        let id = format!("{prefix}-{}", cfg["id"].as_str().unwrap());
        let state = if cfg["controlled"] == true {
            CollapsibleState::controlled(gfx_ui::var::StateCell::new(false))
        } else {
            CollapsibleState::new(cfg["open"] == true)
        };
        state.disabled.set(cfg["disabled"] == true);
        let events = story.events.clone();
        let event_id = id.clone();
        let veto = cfg["veto"] == true;
        self.root.configure(ctx,&state,CollapsibleEvents::new(move |open,e| {
            events.lock().unwrap().push(serde_json::json!({"id":event_id,"open":open,"reason":if e.reason==gfx_ui_shadcn::collapsible::CollapsibleChangeReason::TriggerPress {"trigger-press"}else{"none"}}));
            if veto {e.cancel();}Ok(())
        }))?;
        self.root.automation_id(id.clone()).pad(px(8.0));
        self.root
            .root
            .surface_mut()
            .border_widths(BorderWidths::bottom(1.0))
            .border_color(theme.tokens.get_val().border);
        let label = cfg["label"].as_str().unwrap().to_owned();
        self.trigger.configure(
            ctx,
            &self.root.context(),
            CollapsibleTriggerProps {
                accessible_name: Some(&label),
                disabled: cfg["triggerDisabled"].as_bool(),
                ..Default::default()
            },
        )?;
        self.trigger.automation_id(format!("{id}-trigger"));
        self.trigger
            .content_mut()
            .handle()
            .push_with::<Text, _>(move |text, _| {
                text.text(label);
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        self.panel.automation_id(format!("{id}-panel"));
        self.panel
            .pad(px(4.0))
            .surface_mut()
            .color(theme.tokens.get_val().muted);
        if id == "light-default" && width::enabled() {
            return width::configure(ctx, &mut self.root, &mut self.panel);
        }
        let mounts = Arc::new(AtomicU32::new(0));
        story
            .mounts
            .lock()
            .unwrap()
            .insert(id.clone(), mounts.clone());
        let body_theme = theme.clone();
        let body_id = id.clone();
        self.panel.configure::<Counter, _>(
            ctx,
            &self.root.context(),
            CollapsibleContentProps {
                keep_mounted: cfg["keep"] == true,
                hidden_until_found: cfg["found"] == true,
                ..Default::default()
            },
            move |body, ctx| {
                mounts.fetch_add(1, Ordering::SeqCst);
                body.configure(ctx, &body_theme, &body_id)
            },
        )?;
        if cfg["found"] == true {
            let reveal = self.panel.context();
            let theme = theme.clone();
            self.root
                .root
                .handle()
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: "Find",
                            size: ButtonSize::Xs,
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            reveal.reveal()?;
                            Ok(())
                        }),
                    )?;
                    button
                        .automation_id(format!("{id}-find"))
                        .width(gfx_ui::lib::taffy::Dimension::fit_content())
                        .margin_top(px(8.0));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    }
}
pub fn populate(root: &mut DynChildren, style: Style, story: &Story) -> gfx_ui::errors::Result<()> {
    root.width(pct(100.0))
        .height(pct(100.0))
        .flex_direction(flex_row());
    for (prefix, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let theme = Theme::new(mode, style);
        let story = story.clone();
        root.handle()
            .push_with::<DynChildren, _>(move |panel, ctx| {
                panel
                    .width(pct(50.0))
                    .height(pct(100.0))
                    .pad(px(24.0))
                    .flex_direction(flex_column())
                    .gap(px(12.0));
                panel.surface_mut().color(theme.tokens.get_val().background);
                ctx.provide_text_style(
                    panel.id(),
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(14.0),
                        line_height: Some(20.0.into()),
                        weight: Some(TextWeight::NORMAL),
                        color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                        ..Default::default()
                    },
                )?;
                panel
                    .handle()
                    .push_with::<Text, _>(|text, _| {
                        text.text("Collapsible".to_owned())
                            .font_size(16.0)
                            .line_height(24.0)
                            .weight(TextWeight::MEDIUM);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                for cfg in cases().as_array().unwrap() {
                    let cfg = cfg.clone();
                    let theme = theme.clone();
                    let story = story.clone();
                    panel
                        .handle()
                        .push_with::<Case, _>(move |row, ctx| {
                            row.configure(ctx, &theme, prefix, &cfg, &story)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
