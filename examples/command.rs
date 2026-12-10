//! Native Command and CommandDialog, with a repeatable browser comparison scenario.
#[path = "command/capture.rs"]
mod capture;
#[path = "command/scene.rs"]
mod scene;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
    },
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

struct Case {
    style: String,
    mode: String,
    kind: String,
    direction: LayoutDirection,
}
impl Case {
    fn current() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            kind: std::env::var("SHADCN_CASE").unwrap_or_else(|_| "inline".into()),
            direction: if std::env::var_os("SHADCN_COMMAND_RTL").is_some() {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            },
        }
    }
    fn close(&self) -> bool {
        self.kind == "dialog" && self.style == "vega"
    }
    fn theme(&self) -> Theme {
        Theme::new(
            if self.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if self.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        )
    }
    fn key(&self) -> String {
        let suffix = if self.direction == LayoutDirection::Rtl {
            "-rtl"
        } else {
            ""
        };
        format!("{}-{}-{}{suffix}", self.style, self.mode, self.kind)
    }
}
impl WidgetInit for scene::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.configure(ctx, &Case::current())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}

fn main() -> anyhow::Result<()> {
    if std::env::args().any(|arg| arg == "--verify-scores") {
        return capture::verify_scores();
    }
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Command".into(),
        width: 680,
        height: 660,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-command").step("Use command palette", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
