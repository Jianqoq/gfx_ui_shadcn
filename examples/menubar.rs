//! Native menu bar and browser differential scenario.
#[path = "menubar/capture.rs"]
mod capture;
#[path = "menubar/motion.rs"]
mod motion;
#[path = "menubar/scene.rs"]
mod scene;

use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
        motion::MotionPolicy,
    },
    menubar::Orientation,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

struct Case {
    style: String,
    mode: String,
    direction: Direction,
    orientation: Orientation,
    modal: bool,
    translucent: bool,
    inverted: bool,
    capture_motion: bool,
}
impl Case {
    fn current() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            direction: if std::env::var("SHADCN_DIRECTION").as_deref() == Ok("rtl") {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            orientation: if std::env::var("SHADCN_ORIENTATION").as_deref() == Ok("vertical") {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            },
            modal: std::env::var("SHADCN_MODAL").as_deref() != Ok("false"),
            translucent: std::env::var("SHADCN_TRANSLUCENT").as_deref() == Ok("true"),
            inverted: std::env::var("SHADCN_INVERTED").as_deref() == Ok("true"),
            capture_motion: std::env::var_os("SHADCN_MENUBAR_MOTION").is_some(),
        }
    }

    fn key(&self) -> String {
        let direction = if self.direction == Direction::Rtl {
            "rtl"
        } else {
            "ltr"
        };
        let axis = if self.orientation == Orientation::Vertical {
            "vertical"
        } else {
            "horizontal"
        };
        format!(
            "{}-{}-{direction}-{axis}-{}{}{}",
            self.style,
            self.mode,
            if self.modal { "modal" } else { "nonmodal" },
            if self.inverted { "-inverted" } else { "" },
            if self.translucent { "-glass" } else { "" },
        )
    }
}

impl WidgetInit for scene::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let theme = Theme::new(
            if case.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if case.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        if std::env::var_os("SHADCN_CAPTURE").is_some()
            && std::env::var_os("SHADCN_ANIMATE").is_none()
            && !case.capture_motion
        {
            theme.motion.set(MotionPolicy::Instant);
        }
        Ok(self.configure(ctx, &theme, &case)?)
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Menubar".into(),
        width: 640,
        height: 420,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if Case::current().capture_motion {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("menubar-motion")
                .step("Sample native popup motion", motion::run),
        );
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-menubar")
                .step("Roving, menus, pointer and focus", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
