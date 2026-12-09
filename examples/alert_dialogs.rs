//! Real native confirmation policies and responsive AlertDialog parts, matching the pinned source.
use gfx_ui_shadcn::{
    alert_dialog::*,
    button::{Button, ButtonProps, ButtonVariant},
    dialog::DialogModal,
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
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "support/capture.rs"]
mod capture;
#[path = "support/alert_dialog_fixture.rs"]
mod fixture;
mod alert_dialogs {
    pub mod scenario;
}
fn kind() -> &'static str {
    match std::env::var("SHADCN_KIND").as_deref() {
        Ok("controlled") => "controlled",
        Ok("veto") => "veto",
        Ok("false-policy") => "false-policy",
        Ok("rich") => "rich",
        _ => "default",
    }
}
#[component(hierarchy:root {trigger log alert},initialize:initialize)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: AlertDialogTrigger<Button>,
    #[child]
    log: Text,
    #[child]
    alert: AlertDialog,
    #[default(State::new(String::new()))]
    events: State<String>,
    #[default(State::new(String::new()))]
    phase: State<String>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let mode = if env("SHADCN_MODE", "light") == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if env("SHADCN_STYLE", "nova") == "vega" {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background)
            .pad(px(24.0))
            .align_items(align_start());
        let state = if kind() == "controlled" {
            AlertDialogState::controlled(StateCell::new(false))
        } else {
            AlertDialogState::default()
        };
        if kind() == "false-policy" {
            state.modal.set(DialogModal::NonModal);
            state.disable_pointer_dismissal.set(false);
        }
        let log = self.events.clone();
        let moving = self.phase.clone();
        let done = self.phase.clone();
        let events = AlertDialogEvents {
            on_open_change: Some(std::rc::Rc::new(move |open, event| {
                let reason = match event.reason {
                    AlertDialogChangeReason::TriggerPress => "trigger-press",
                    AlertDialogChangeReason::EscapeKey => "escape-key",
                    AlertDialogChangeReason::ClosePress => "close-press",
                    _ => "other",
                };
                log.set(format!("{}{open}:{reason};", log.get_ref()));
                if kind() == "veto" && !open {
                    event.cancel();
                } else {
                    moving.set("moving".to_owned());
                }
                Ok(())
            })),
            on_open_change_complete: Some(std::rc::Rc::new(move |open| {
                done.set(if open { "open" } else { "closed" }.to_owned());
                Ok(())
            })),
        };
        let props = AlertDialogProps {
            size: if env("SHADCN_SIZE", "default") == "sm" {
                AlertDialogSize::Sm
            } else {
                AlertDialogSize::Default
            },
            ..Default::default()
        };
        let phase = self.phase.clone();
        let actions = StateCell::new(0);
        if kind() == "rich" {
            self.alert.configure::<fixture::Rich, _>(
                ctx,
                &theme,
                &state,
                props,
                events,
                move |body, ctx, context| body.configure(ctx, context, &phase, &actions),
            )?;
        } else if std::env::var_os("SHADCN_MEDIA").is_some() {
            self.alert.configure::<fixture::Media, _>(
                ctx,
                &theme,
                &state,
                props,
                events,
                move |body, ctx, context| body.configure(ctx, context, &phase, &actions),
            )?;
        } else {
            self.alert.configure::<fixture::Plain, _>(
                ctx,
                &theme,
                &state,
                props,
                events,
                move |body, ctx, context| body.configure(ctx, context, &phase, &actions),
            )?;
        }
        self.trigger.configure(
            ctx,
            &theme,
            &self.alert.context(),
            ButtonProps {
                label: "Show alert dialog",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            None,
            AlertDialogActionEvents::default(),
        )?;
        self.trigger.automation_id("trigger");
        self.log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("events")
            .semantic_value(&self.events);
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
fn env(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_owned())
}
fn main() -> anyhow::Result<()> {
    let width = if std::env::var_os("SHADCN_NARROW").is_some() {
        480
    } else {
        960
    };
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Alert Dialog".into(),
        width,
        height: 720,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let suffix = if width < 640 { "-narrow" } else { "" };
        let media = if std::env::var_os("SHADCN_MEDIA").is_some() {
            "media"
        } else {
            "plain"
        };
        let mut prefix = format!(
            "artifacts/native-alert-dialogs-{}-{}-{}-{media}{suffix}",
            env("SHADCN_STYLE", "nova"),
            env("SHADCN_MODE", "light"),
            env("SHADCN_SIZE", "default")
        );
        if kind() != "default" {
            prefix.push_str(&format!("-case-{}", kind()));
        }
        window =
            window.spawn_automation_test(1, alert_dialogs::scenario::build(width, prefix, kind()));
    }
    AppRunner::new(Demo { window }).run(())
}
