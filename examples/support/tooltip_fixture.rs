//! Actual Root/Provider/Trigger fixture matching the immutable browser scenario.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        props::BorderRadius,
        var::{State, StateCell},
    },
    style::Style,
    theme::{Mode, Theme},
    tooltip::*,
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {top {a b} controls {outside disable control} tip_a tip_b events phase_a phase_b open_a open_b})]
pub struct Body {
    #[child]
    pub root: Rect,
    #[child]
    top: Rect,
    #[child]
    pub a: TooltipTrigger,
    #[child]
    pub b: TooltipTrigger,
    #[child]
    controls: Rect,
    #[child]
    outside: TooltipButton,
    #[child]
    disable: TooltipButton,
    #[child]
    control: TooltipButton,
    #[child]
    tip_a: Tooltip,
    #[child]
    tip_b: Tooltip,
    #[child]
    events: Text,
    #[child]
    phase_a: Text,
    #[child]
    phase_b: Text,
    #[child]
    open_a: Text,
    #[child]
    open_b: Text,
    #[default(State::new("[]".to_owned()))]
    log: State<String>,
    #[default(State::new("closed".to_owned()))]
    a_phase: State<String>,
    #[default(State::new("closed".to_owned()))]
    b_phase: State<String>,
}
fn reason(reason: TooltipChangeReason) -> &'static str {
    match reason {
        TooltipChangeReason::TriggerHover => "trigger-hover",
        TooltipChangeReason::TriggerFocus => "trigger-focus",
        TooltipChangeReason::TriggerPress => "trigger-press",
        TooltipChangeReason::EscapeKey => "escape-key",
        TooltipChangeReason::OutsidePress => "outside-press",
        TooltipChangeReason::Disabled => "disabled",
        TooltipChangeReason::ImperativeAction => "imperative-action",
        TooltipChangeReason::None => "none",
        _ => "other",
    }
}
impl Body {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: Style,
        mode: Mode,
        kind: &'static str,
        no_hover: bool,
    ) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.top
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(24.0))
            .width(px(592.0))
            .height(px(272.0))
            .pad(px(120.0))
            .flex_direction(flex_row())
            .gap(px(40.0));
        self.controls
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(296.0))
            .flex_direction(flex_row());
        let records = Rc::new(RefCell::new(Vec::new()));
        let controlled = StateCell::new(false);
        let a_state = if kind == "controlled" {
            TooltipState::controlled(controlled.clone())
        } else {
            TooltipState::default()
        };
        let b_state = TooltipState::default();
        for (tip, name, state, phase) in [
            (&mut self.tip_a, "a", &a_state, self.a_phase.clone()),
            (&mut self.tip_b, "b", &b_state, self.b_phase.clone()),
        ] {
            let records = records.clone();
            let log = self.log.clone();
            tip.configure::<Text, _>(
                ctx,
                &theme,
                state,
                TooltipProps {
                    disable_hoverable_popup: no_hover,
                    ..TooltipProps::default()
                },
                TooltipEvents {
                    on_open_change: Some(Rc::new(move |open, e| {
                        records.borrow_mut().push(
                            serde_json::json!({"name":name,"open":open,"reason":reason(e.reason)}),
                        );
                        log.set(serde_json::to_string(&*records.borrow())?);
                        if kind == "veto" {
                            e.cancel();
                        }
                        Ok(())
                    })),
                    on_open_change_complete: Some(Rc::new(move |open| {
                        phase.set(if open { "open" } else { "closed" }.to_owned());
                        Ok(())
                    })),
                },
                move |content, _, _| {
                    content.inner.popup.automation_id(format!("{name}-popup"));
                    content
                        .body_mut()
                        .text(
                            if name == "a" {
                                "Tooltip A"
                            } else {
                                "Tooltip B"
                            }
                            .to_owned(),
                        )
                        .automation_id(format!("{name}-text"));
                    Ok(())
                },
            )?;
        }
        for (trigger, name, context) in [
            (&mut self.a, "a", self.tip_a.context()),
            (&mut self.b, "b", self.tip_b.context()),
        ] {
            trigger.configure(
                ctx,
                &theme,
                &context,
                TooltipTriggerProps {
                    options: TooltipTriggerOptions {
                        close_on_click: !(name == "a" && kind == "keepOnClick"),
                        ..Default::default()
                    },
                    ..TooltipTriggerProps::new(TooltipButtonProps {
                        label: if name == "a" {
                            "Trigger A"
                        } else {
                            "Trigger B"
                        },
                        ..Default::default()
                    })
                },
                TooltipActionEvents::default(),
            )?;
            trigger
                .automation_id(format!("{name}-trigger"))
                .width(px(100.0))
                .height(px(32.0))
                .justify_content(justify_center());
            trigger.inner.root.border_radius(BorderRadius::all(8.0));
            trigger.inner.root.color(
                theme
                    .tokens
                    .map_state(|t| gfx_ui::Brush::Solid(t.secondary)),
            );
        }
        self.outside.configure_action(
            ctx,
            &theme,
            TooltipButtonProps {
                label: "Outside",
                ..Default::default()
            },
            gfx_ui_shadcn::dialog::DialogActionState {
                disabled: &StateCell::new(false),
                expanded: None,
                has_popup: false,
            },
            gfx_ui_shadcn::button::ButtonEvents::default(),
        )?;
        self.outside.automation_id("outside");
        let disabled = a_state.disabled.clone();
        self.disable.configure_action(
            ctx,
            &theme,
            TooltipButtonProps {
                label: "Disable A",
                ..Default::default()
            },
            gfx_ui_shadcn::dialog::DialogActionState {
                disabled: &StateCell::new(false),
                expanded: None,
                has_popup: false,
            },
            gfx_ui_shadcn::button::ButtonEvents::new(move |_| {
                disabled.set(!disabled.get_val());
                Ok(())
            }),
        )?;
        self.disable.automation_id("disable");
        self.control.configure_action(
            ctx,
            &theme,
            TooltipButtonProps {
                label: "Set open",
                ..Default::default()
            },
            gfx_ui_shadcn::dialog::DialogActionState {
                disabled: &StateCell::new(false),
                expanded: None,
                has_popup: false,
            },
            gfx_ui_shadcn::button::ButtonEvents::new(move |_| {
                controlled.set(!controlled.get_val());
                Ok(())
            }),
        )?;
        self.control.automation_id("control");
        for (text, id, context) in [
            (&mut self.open_a, "open-a", self.tip_a.context()),
            (&mut self.open_b, "open-b", self.tip_b.context()),
        ] {
            text.width(px(0.0))
                .height(px(0.0))
                .automation_id(id)
                .semantic_value(gfx_ui::semantics::SemanticValue::computed(move || {
                    gfx_ui::semantics::AutomationValue::Text(context.is_open().to_string())
                }));
        }

        for (text, id, value) in [
            (&mut self.events, "events", &self.log),
            (&mut self.phase_a, "phase-a", &self.a_phase),
            (&mut self.phase_b, "phase-b", &self.b_phase),
        ] {
            text.width(px(0.0))
                .height(px(0.0))
                .automation_id(id)
                .semantic_value(value);
        }
        Ok(())
    }
}
