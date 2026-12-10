//! Windows/native acceptance of the pinned Base Drawer parts.
#[path = "drawer/capture.rs"]
mod capture;
#[path = "drawer/scene.rs"]
mod scene;
#[path = "drawer/stack_motion.rs"]
mod stack_motion;

use gfx_ui_shadcn::{
    drawer::DrawerDirection,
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
    style: Style,
    mode: Mode,
    scene: String,
    motion: bool,
}
impl Case {
    fn current() -> Self {
        Self {
            style: if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
            mode: if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            scene: std::env::var("SHADCN_CASE").unwrap_or_else(|_| "down".into()),
            motion: std::env::var_os("SHADCN_MOTION").is_some()
                || (std::env::var_os("SHADCN_CAPTURE").is_none()
                    && std::env::var_os("SHADCN_DRAWER_INSTANT").is_none()),
        }
    }
    fn theme(&self) -> Theme {
        let theme = Theme::new(self.mode, self.style);
        if !self.motion {
            theme.motion.set(MotionPolicy::Instant);
        }
        theme
    }
    fn size(&self) -> (u32, u32) {
        match self.scene.as_str() {
            "up" => (430, 620),
            "left" => (600, 560),
            "right" | "nested" => (880, 620),
            _ => (720, 620),
        }
    }
    fn direction(&self) -> DrawerDirection {
        match self.scene.as_str() {
            "up" => DrawerDirection::Up,
            "left" => DrawerDirection::Left,
            "right" => DrawerDirection::Right,
            _ => DrawerDirection::Down,
        }
    }
    fn key(&self) -> String {
        format!(
            "{:?}-{:?}-{}{}",
            self.style,
            self.mode,
            self.scene,
            if self.motion { "-motion" } else { "" }
        )
        .to_ascii_lowercase()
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
    let (width, height) = Case::current().size();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Drawer".into(),
        width,
        height,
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
            AutomationScenario::new("native-drawer").step("Use native Drawer parts", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
