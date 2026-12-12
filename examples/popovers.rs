//! Real native Popover acceptance; same parts, geometry and actions as the pinned browser fixture.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell},
    },
    popover::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "support/capture.rs"]
mod capture;
mod popovers {
    pub mod body;
    pub mod hover;
    pub mod keyboard;
    pub mod scenario;
}
use popovers::body::Body;

fn env(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_owned())
}
fn kind() -> &'static str {
    match std::env::var("SHADCN_KIND").as_deref() {
        Ok("controlled") => "controlled",
        Ok("typography") => "typography",
        Ok("veto") => "veto",
        Ok("modal") => "modal",
        Ok("hover") => "hover",
        Ok("hover-controlled") => "hover-controlled",
        Ok("hover-veto") => "hover-veto",
        Ok("hover-disabled") => "hover-disabled",
        Ok("hover-modal") => "hover-modal",
        _ => "default",
    }
}
#[component(hierarchy:root {trigger second outside events phase counter completed popup},initialize:initialize)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: PopoverTrigger<Button>,
    #[child]
    second: PopoverTrigger<Button>,
    #[child]
    outside: Button,
    #[child]
    events: Text,
    #[child]
    phase: Text,
    #[child]
    counter: Text,
    #[child]
    completed: Text,
    #[child]
    popup: Popover,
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
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        let state = if kind() == "controlled" || kind() == "hover-controlled" {
            PopoverState::controlled(StateCell::new(false))
        } else {
            PopoverState::default()
        };
        if kind() == "modal" || kind() == "hover-modal" {
            state.modal.set(PopoverModal::Modal);
        }
        let events = State::new(String::new());
        let phase = State::new("closed".to_owned());
        let counter = State::new("0".to_owned());
        let completed = State::new(String::new());
        for (node, id, source) in [
            (&mut self.events, "events", &events),
            (&mut self.phase, "phase", &phase),
            (&mut self.counter, "counter", &counter),
            (&mut self.completed, "complete", &completed),
        ] {
            node.position(absolute())
                .width(px(0.0))
                .height(px(0.0))
                .automation_id(id)
                .semantic_value(source);
        }
        self.popup.configure::<Body, _>(
            ctx,
            &theme,
            &state,
            PopoverProps::default(),
            PopoverEvents {
                on_open_change: Some(std::rc::Rc::new(move |open, e| {
                    let reason = match e.reason {
                        PopoverChangeReason::TriggerPress => "trigger-press",
                        PopoverChangeReason::TriggerHover => "trigger-hover",
                        PopoverChangeReason::EscapeKey => "escape-key",
                        PopoverChangeReason::OutsidePress => "outside-press",
                        PopoverChangeReason::FocusOut => "focus-out",
                        _ => "other",
                    };
                    events.set(format!("{}{open}:{reason};", events.get_ref()));
                    if (kind() == "veto" || kind() == "hover-veto") && !open {
                        e.cancel();
                    }
                    Ok(())
                })),
                on_open_change_complete: Some(std::rc::Rc::new(move |open| {
                    completed.set(format!("{}{open};", completed.get_ref()));
                    phase.set(if open { "open" } else { "closed" }.to_owned());
                    Ok(())
                })),
            },
            |content, ctx, context| {
                content.inner.popup.automation_id("content");
                let body = content.body_mut();
                body.configure(ctx, context, ButtonEvents::default())?;
                if kind() == "typography" {
                    use gfx_ui::{
                        Brush, Color,
                        text::{TextStyle, TextWeight},
                    };
                    ctx.provide_text_style(
                        body.header.id(),
                        TextStyle {
                            font_size: Some(18.0),
                            line_height: Some(26.0.into()),
                            weight: Some(TextWeight::BOLD),
                            color: Some(Brush::Solid(Color::rgb(153, 27, 27))),
                            ..Default::default()
                        },
                    )?;
                }
                Ok(())
            },
        )?;
        let disabled = StateCell::new(kind() == "hover-disabled");
        let hover = PopoverHoverOptions {
            enabled: kind().starts_with("hover"),
            delay: std::time::Duration::from_millis(
                env("SHADCN_HOVER_DELAY", "300").parse().unwrap(),
            ),
            close_delay: std::time::Duration::from_millis(
                env("SHADCN_HOVER_CLOSE_DELAY", "0").parse().unwrap(),
            ),
        };
        for (trigger, id, label, x, y) in [
            (&mut self.trigger, "trigger", "Open popover", 100.0, 80.0),
            (&mut self.second, "second", "Other anchor", 700.0, 560.0),
        ] {
            trigger.configure(
                ctx,
                &theme,
                &self.popup.context(),
                PopoverTriggerProps {
                    hover,
                    ..PopoverTriggerProps::new(ButtonProps {
                        label,
                        disabled: Some(&disabled),
                        variant: ButtonVariant::Outline,
                        ..Default::default()
                    })
                },
                PopoverActionEvents::default(),
            )?;
            trigger
                .automation_id(id)
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(y));
        }
        self.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Outside action",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let n = counter.get_ref().parse::<u32>()? + 1;
                counter.set(n.to_string());
                Ok(())
            }),
        )?;
        self.outside
            .automation_id("outside")
            .position(absolute())
            .inset_left(px(500.0))
            .inset_top(px(80.0));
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
        title: "shadcn/ui - Native Popover".into(),
        width: 960,
        height: 720,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let prefix = format!(
            "artifacts/native-popovers-{}-{}-{}",
            env("SHADCN_STYLE", "nova"),
            env("SHADCN_MODE", "light"),
            kind()
        );
        window = window.spawn_automation_test(
            1,
            if std::env::var_os("SHADCN_POPOVER_KEYBOARD").is_some() {
                popovers::keyboard::build(kind())
            } else if kind().starts_with("hover") {
                popovers::hover::build(prefix, env("SHADCN_HOVER_CASE", kind()))
            } else {
                popovers::scenario::build(prefix, kind())
            },
        );
    }
    AppRunner::new(Demo { window }).run(())
}
