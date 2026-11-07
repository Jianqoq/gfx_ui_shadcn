//! Native DX12 acceptance and a minimal Sonner host.
#[path = "sonner/verify.rs"]
mod verify;

use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    direction::Direction,
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        var::{State, StateCell},
    },
    sonner::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use serde_json::json;
use std::{rc::Rc, time::Duration};

struct Case {
    name: String,
    style: Style,
    mode: Mode,
    width: u32,
    placement: bool,
    motion: bool,
}
impl Case {
    fn current() -> Self {
        let name = std::env::var("SHADCN_SONNER").unwrap_or_else(|_| "nova-light-820".into());
        let mut segments = name.split('-');
        let style = if segments.next() == Some("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if segments.next() == Some("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let width = segments.next().and_then(|n| n.parse().ok()).unwrap_or(820);
        Self {
            name,
            style,
            mode,
            width,
            placement: std::env::var_os("SHADCN_SONNER_PLACEMENT").is_some(),
            motion: std::env::var_os("SHADCN_SONNER_MOTION").is_some(),
        }
    }
}

#[component(hierarchy:root {outside})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    outside: Button,
}
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: Toaster<Page>,
}
fn persistent(id: &str) -> SonnerOptions {
    SonnerOptions {
        id: Some(id.into()),
        duration: Some(SonnerDuration::Persistent),
        ..Default::default()
    }
}
fn bump(state: &StateCell<[u32; 4]>, index: usize) -> u32 {
    let mut counts = state.get_val();
    counts[index] += 1;
    state.set(counts);
    counts[index]
}
fn add_demo_commands(
    ctx: &mut BuildContext,
    root: &impl Widget,
    manager: &SonnerManager,
    counts: &StateCell<[u32; 4]>,
) -> anyhow::Result<()> {
    for (command, id, title, description, kind) in [
        (
            "sonner.save",
            "save",
            "Replay saved",
            "Historical data is ready.",
            SonnerKind::Success,
        ),
        (
            "sonner.warn",
            "warning",
            "Delayed data",
            "The source has not responded.",
            SonnerKind::Warning,
        ),
        (
            "sonner.fail",
            "error",
            "Order rejected",
            "The market is closed.",
            SonnerKind::Error,
        ),
        (
            "sonner.swipe",
            "swipe",
            "Swipe to dismiss",
            "Drag the card to the right.",
            SonnerKind::Info,
        ),
        (
            "sonner.timed",
            "timed",
            "Expiring soon",
            "",
            SonnerKind::Info,
        ),
        (
            "sonner.loading",
            "loading",
            "Importing prices",
            "",
            SonnerKind::Loading,
        ),
        (
            "sonner.loaded",
            "loading",
            "Prices imported",
            "",
            SonnerKind::Success,
        ),
    ] {
        let manager = manager.clone();
        let counts = counts.clone();
        root.register_command(
            ctx,
            &Command::new(command, title, move |_| {
                let mut options = persistent(id);
                options.description = Some(description.into());
                match id {
                    "save" => {
                        options.close_button = Some(false);
                        let count = counts.clone();
                        options.action = Some(SonnerAction::new("Undo", move || {
                            Ok(if bump(&count, 0) == 1 {
                                ActionOutcome::KeepOpen
                            } else {
                                ActionOutcome::Dismiss
                            })
                        }));
                    }
                    "warning" => {
                        let count = counts.clone();
                        options.cancel = Some(SonnerAction::new("Cancel", move || {
                            bump(&count, 1);
                            Ok(ActionOutcome::Dismiss)
                        }));
                    }
                    "error" | "swipe" => {
                        let count = counts.clone();
                        options.on_dismiss = Some(Rc::new(move |_| {
                            bump(&count, 2);
                        }));
                    }
                    "timed" => {
                        options.duration = Some(SonnerDuration::After(Duration::from_millis(1300)));
                        let count = counts.clone();
                        options.on_auto_close = Some(Rc::new(move |_| {
                            bump(&count, 3);
                        }));
                    }
                    _ => {}
                }
                manager.show(title, kind, options);
                Ok(())
            }),
        )?;
    }
    let update = manager.clone();
    root.register_command(ctx, &Command::new("sonner.update", "Update warning", move |_| {
        update.warning("Delayed data", SonnerOptions {
            description: Some("Several updates are taking longer than expected. Check the source before running the replay again.".into()),
            ..persistent("warning")
        });
        Ok(())
    }))?;
    let place = manager.clone();
    root.register_command(
        ctx,
        &Command::new("sonner.place", "Place multiple notifications", move |_| {
            for (id, title, description, kind, position) in [
                (
                    "left",
                    "Top left",
                    "An information toast.",
                    SonnerKind::Info,
                    Some(Position::TopLeft),
                ),
                (
                    "center",
                    "Top center",
                    "A separate stack.",
                    SonnerKind::Error,
                    Some(Position::TopCenter),
                ),
                (
                    "right",
                    "Bottom right",
                    "The default stack.",
                    SonnerKind::Success,
                    None,
                ),
            ] {
                place.show(
                    title,
                    kind,
                    SonnerOptions {
                        position,
                        description: Some(description.into()),
                        ..persistent(id)
                    },
                );
            }
            Ok(())
        }),
    )?;
    let custom = manager.clone();
    root.register_command(
        ctx,
        &Command::new("sonner.custom", "Show a native widget", move |_| {
            custom.custom::<Text>("Native custom content", persistent("custom"), |text, _| {
                text.text("Native custom content".to_owned())
                    .font_size(14.0)
                    .line_height(20.0)
                    .automation_id("sonner-custom-child");
                Ok(())
            });
            Ok(())
        }),
    )?;
    let close = manager.clone();
    root.register_command(
        ctx,
        &Command::new("sonner.clear", "Clear notifications", move |_| {
            close.dismiss_all();
            Ok(())
        }),
    )?;
    Ok(())
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let theme = Theme::new(case.mode, case.style);
        if !case.motion {
            theme.motion.set(MotionPolicy::Instant);
        }
        let manager = SonnerManager::new();
        self.root.configure(
            ctx,
            &theme,
            Some(&manager),
            ToasterProps {
                visible_toasts: 2,
                close_button: true,
                rich_colors: case.placement,
                direction: if case.placement {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                },
                ..Default::default()
            },
        )?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .automation_id("page");
        self.root
            .content
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.root.content.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Outside control",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.root.content.outside.automation_id("outside");
        let report = State::new(String::new());
        self.root.semantic_value(&report);
        let counts = StateCell::new([0, 0, 0, 0]);
        let entries = self.root.entries();
        add_demo_commands(ctx, self.root.as_ref(), &manager, &counts)?;
        self.root.register_command(
            ctx,
            &Command::new("sonner.read", "Read active notifications", move |_| {
                let ids: Vec<_> = entries
                    .get_ref()
                    .iter()
                    .map(|row| row.id.to_string())
                    .collect();
                report.set(json!({"ids": ids, "counts": counts.get_val()}).to_string());
                Ok(())
            }),
        )?;
        if std::env::var_os("SHADCN_CAPTURE").is_none() {
            self.root.root.on_mounted(ctx, move |_| {
                manager.success(
                    "Replay saved",
                    SonnerOptions {
                        description: Some("Historical data is ready.".into()),
                        ..persistent("save")
                    },
                );
                Ok(())
            });
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let case = Case::current();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Sonner".into(),
        width: case.width,
        height: 560,
        pixel_align: true,
        base_color: Tokens::neutral(case.mode).background,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-sonner").step("Use native Sonner", verify::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
