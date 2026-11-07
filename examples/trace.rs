//! Native Trace sample and browser-comparison entry point.
#[path = "trace/capture.rs"]
mod capture;
#[path = "trace/scene.rs"]
mod scene;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
        motion::MotionPolicy,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

pub struct Case {
    style: String,
    mode: String,
    scene: String,
}
impl Case {
    fn current() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            scene: std::env::var("SHADCN_CASE").unwrap_or_else(|_| "wide".into()),
        }
    }

    fn theme(&self) -> Theme {
        let theme = Theme::new(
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
        );
        if !self.motion() && std::env::var_os("SHADCN_CAPTURE").is_some() {
            theme.motion.set(MotionPolicy::Instant);
        }
        theme
    }
    fn rtl(&self) -> bool {
        matches!(self.scene.as_str(), "rtl" | "motion-rtl")
    }
    fn motion(&self) -> bool {
        self.scene.starts_with("motion-")
    }
    fn key(&self) -> String {
        if self.motion() {
            format!("{}-{}", self.mode, self.scene)
        } else {
            format!("{}-{}-{}", self.style, self.mode, self.scene)
        }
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
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Trace".into(),
        width: 720,
        height: 620,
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
            AutomationScenario::new("native-trace").step("Use native Trace parts", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
