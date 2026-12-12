//! Native counterpart of reference/dropdown-menu.tsx.
#[path = "dropdown_menu/actions.rs"]
mod actions;
#[path = "dropdown_menu/capture.rs"]
mod capture;
#[path = "dropdown_menu/press.rs"]
mod press;
#[path = "dropdown_menu/scene.rs"]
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
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

struct Choice {
    style: String,
    mode: String,
    direction: Direction,
    modal: bool,
}
impl Choice {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".to_owned()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned()),
            direction: if std::env::var("SHADCN_DIRECTION").as_deref() == Ok("rtl") {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            modal: std::env::var("SHADCN_MODAL").as_deref() != Ok("false"),
        }
    }
    fn name(&self) -> String {
        format!(
            "{}-{}-{}-{}",
            self.style,
            self.mode,
            if self.direction == Direction::Rtl {
                "rtl"
            } else {
                "ltr"
            },
            if self.modal { "modal" } else { "nonmodal" }
        )
    }
}

impl WidgetInit for scene::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let choice = Choice::read();
        let theme = Theme::new(
            if choice.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if choice.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        if std::env::var_os("SHADCN_CAPTURE").is_some()
            && std::env::var_os("SHADCN_ANIMATE").is_none()
        {
            theme.motion.set(MotionPolicy::Instant);
        }
        self.configure(ctx, &theme, &choice)
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Dropdown Menu".into(),
        width: 640,
        height: 420,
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
            AutomationScenario::new("native-dropdown-menu").step(
                "Native menu navigation, checked state, nesting and dismissal",
                capture::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
