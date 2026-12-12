//! The same retained child controls and two-link root as the independent browser fixture.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    dialog::{DialogAction, DialogActionState, DialogButton, DialogButtonProps},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        command::Command,
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        props::BorderRadius,
        var::{State, StateCell},
    },
    hover_card::*,
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[component(hierarchy:root {title description action})]
pub struct Body {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    description: Text,
    #[child]
    action: Button,
    #[default(State::new("Count 0".to_owned()))]
    count: State<String>,
}
impl Body {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(px(10.0))
            .automation_id("body");
        self.title.text("Preview".to_owned()).automation_id("title");
        self.description
            .text("Retained native content".to_owned())
            .automation_id("description");
        let count = Rc::new(Cell::new(0));
        let label = self.count.clone();
        self.action.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Count 0",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                count.set(count.get() + 1);
                label.set(format!("Count {}", count.get()));
                Ok(())
            }),
        )?;
        self.action.width(pct(100.0)).automation_id("action");
        self.action
            .label
            .text(&self.count)
            .semantic_value(&self.count)
            .automation_id("counter");
        Ok(())
    }
}
#[component(hierarchy:root {trigger second outside control card events completed navigation phase open},initialize:initialize)]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: HoverCardTrigger,
    #[child]
    second: HoverCardTrigger,
    #[child]
    outside: DialogButton,
    #[child]
    control: DialogButton,
    #[child]
    card: HoverCard,
    #[child]
    events: Text,
    #[child]
    completed: Text,
    #[child]
    navigation: Text,
    #[child]
    phase: Text,
    #[child]
    open: Text,
    #[default(State::new("[]".to_owned()))]
    log: State<String>,
    #[default(State::new("[]".to_owned()))]
    completions: State<String>,
    #[default(State::new("0".to_owned()))]
    navigations: State<String>,
    #[default(State::new("closed".to_owned()))]
    phase_value: State<String>,
}
fn reason(reason: HoverCardChangeReason) -> &'static str {
    match reason {
        HoverCardChangeReason::TriggerHover => "trigger-hover",
        HoverCardChangeReason::TriggerFocus => "trigger-focus",
        HoverCardChangeReason::OutsidePress => "outside-press",
        HoverCardChangeReason::EscapeKey => "escape-key",
        HoverCardChangeReason::None => "none",
        _ => "other",
    }
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let kind = super::kind();
        let theme = Theme::new(super::mode(), super::style());
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        let controlled = StateCell::new(false);
        let state = if kind == "controlled" {
            HoverCardState::controlled(controlled.clone())
        } else {
            HoverCardState::default()
        };
        let records = Rc::new(RefCell::new(Vec::new()));
        let log = self.log.clone();
        let done = Rc::new(RefCell::new(Vec::new()));
        let completions = self.completions.clone();
        let phase = self.phase_value.clone();
        self.card.configure::<Body, _>(
            ctx,
            &theme,
            &state,
            HoverCardProps::default(),
            HoverCardEvents {
                on_open_change: Some(Rc::new(move |open, e| {
                    records
                        .borrow_mut()
                        .push(serde_json::json!({"open":open,"reason":reason(e.reason)}));
                    log.set(serde_json::to_string(&*records.borrow())?);
                    if kind == "veto" {
                        e.cancel();
                    }
                    Ok(())
                })),
                on_open_change_complete: Some(Rc::new(move |open| {
                    done.borrow_mut().push(open);
                    completions.set(serde_json::to_string(&*done.borrow())?);
                    phase.set(if open { "open" } else { "closed" }.to_owned());
                    Ok(())
                })),
            },
            |content, ctx, context| {
                content.inner.popup.automation_id("content");
                content.body_mut().configure(ctx, &context.theme()?)
            },
        )?;
        let navigation = Rc::new(Cell::new(0));
        // The application can cancel the popup action on an ordinary link or
        // a placeholder. Canceling just the link default leaves the action intact.
        let veto = StateCell::new(false);
        let arm = veto.clone();
        ctx.register_command(
            self.id(),
            &Command::new(
                "veto-trigger",
                "Suppress the next trigger action",
                move |_| {
                    arm.set(true);
                    Ok(())
                },
            ),
        )?;
        self.trigger.on_activated(ctx, move |event| {
            event.prevent_default();
            if veto.get_val() {
                veto.set(false);
                event.prevent_component_action();
            }
            Ok(())
        });
        for (trigger, id, label, x, y) in [
            (&mut self.trigger, "trigger", "Preview A", 100.0, 80.0),
            (&mut self.second, "second", "Preview B", 700.0, 520.0),
        ] {
            let inline = kind == "inline" && id == "trigger";
            let count = navigation.clone();
            let log = self.navigations.clone();
            trigger.configure(
                ctx,
                &theme,
                &self.card.context(),
                HoverCardTriggerProps {
                    action: HoverCardLinkProps {
                        label: if inline { super::inline::LABEL } else { label },
                        href: if kind == "placeholder" {
                            None
                        } else {
                            Some(if id == "trigger" {
                                "#trigger"
                            } else {
                                "#second"
                            })
                        },
                        ..Default::default()
                    },
                    options: HoverCardTriggerOptions {
                        delay: if kind == "timed-close" {
                            std::time::Duration::ZERO
                        } else if inline {
                            std::time::Duration::from_millis(220)
                        } else {
                            std::time::Duration::from_millis(600)
                        },
                        ..Default::default()
                    },
                    payload: None,
                    options_source: None,
                },
                HoverCardActionEvents::new(move |_| {
                    count.set(count.get() + 1);
                    log.set(count.get().to_string());
                    Ok(ChangeDecision::Accept)
                }),
            )?;
            if inline {
                trigger
                    .position(absolute())
                    .inset_left(px(280.0))
                    .inset_top(px(super::inline::top()))
                    .width(px(188.0))
                    .automation_id(id);
                trigger
                    .inner
                    .label
                    .width(px(188.0))
                    .font_size(14.0)
                    .line_height(20.0);
                continue;
            }
            trigger
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(y))
                .width(px(120.0))
                .height(px(32.0))
                .align_items(align_center())
                .justify_content(justify_center())
                .automation_id(id);
            trigger
                .inner
                .root
                .border_radius(BorderRadius::all(8.0))
                .color(
                    theme
                        .tokens
                        .map_state(|t| gfx_ui::Brush::Solid(t.secondary)),
                );
        }
        self.outside.configure_action(
            ctx,
            &theme,
            DialogButtonProps {
                label: "Outside",
                ..Default::default()
            },
            DialogActionState {
                disabled: &StateCell::new(false),
                expanded: None,
                has_popup: false,
            },
            ButtonEvents::default(),
        )?;
        self.outside
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(300.0))
            .automation_id("outside");
        self.control.configure_action(
            ctx,
            &theme,
            DialogButtonProps {
                label: "Set open",
                ..Default::default()
            },
            DialogActionState {
                disabled: &StateCell::new(false),
                expanded: None,
                has_popup: false,
            },
            ButtonEvents::new(move |_| {
                controlled.set(!controlled.get_val());
                Ok(())
            }),
        )?;
        self.control
            .position(absolute())
            .inset_left(px(100.0))
            .inset_top(px(300.0))
            .automation_id("control");
        for (text, id, value) in [
            (&mut self.events, "events", &self.log),
            (&mut self.completed, "completed", &self.completions),
            (&mut self.navigation, "navigation", &self.navigations),
            (&mut self.phase, "phase", &self.phase_value),
        ] {
            text.width(px(0.0))
                .height(px(0.0))
                .automation_id(id)
                .semantic_value(value);
        }
        let context = self.card.context();
        self.open
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("open")
            .semantic_value(gfx_ui::semantics::SemanticValue::computed(move || {
                gfx_ui::semantics::AutomationValue::Text(context.is_open().to_string())
            }));
        Ok(())
    }
}
