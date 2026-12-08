//! The pinned Calendar cases can be exercised in a real native window.
#[path = "calendar/capture.rs"]
mod capture;
#[path = "calendar/scene.rs"]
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

struct Case {
    style: String,
    mode: String,
    kind: String,
}
impl Case {
    fn current() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            kind: std::env::var("SHADCN_CASE").unwrap_or_else(|_| "single".into()),
        }
    }
    fn theme(&self) -> Theme {
        let t = Theme::new(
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
        if std::env::var_os("SHADCN_CAPTURE").is_some()
            && !matches!(
                self.kind.as_str(),
                "motion-ltr" | "motion-rtl" | "motion-focus"
            )
        {
            t.motion.set(MotionPolicy::Instant);
        }
        t
    }
    fn width(&self) -> u32 {
        if self.kind == "rtl" { 680 } else { 880 }
    }
    fn key(&self) -> String {
        format!("{}-{}-{}", self.style, self.mode, self.kind)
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
    let case = Case::current();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Calendar".into(),
        width: case.width(),
        height: 640,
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
            AutomationScenario::new("native-calendar").step("Use native Calendar", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
