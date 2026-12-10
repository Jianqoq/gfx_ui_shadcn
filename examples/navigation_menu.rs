//! Real native Navigation Menu, including controlled placement and routed links.
#[path = "navigation_menu/capture.rs"]
mod capture;
#[path = "navigation_menu/scene.rs"]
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
    navigation_menu::Orientation,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

fn dimension(key: &str) -> anyhow::Result<Option<f32>> {
    let value = std::env::var(key)
        .ok()
        .map(|raw| raw.parse::<f32>())
        .transpose()?;
    anyhow::ensure!(
        value.is_none_or(|v| v.is_finite() && v >= 0.),
        "{key} must be finite and nonnegative"
    );
    Ok(value)
}

struct Case {
    style: String,
    mode: String,
    direction: Direction,
    orientation: Orientation,
    edge: bool,
    scoped_direction: bool,
    controlled_focus: bool,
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
            edge: std::env::var("SHADCN_EDGE").as_deref() == Ok("true"),
            scoped_direction: std::env::var_os("SHADCN_NAVIGATION_DIRECTION_SCOPES").is_some(),
            controlled_focus: std::env::var_os("SHADCN_NAVIGATION_CONTROLLED_FOCUS").is_some(),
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
        let edge = if self.edge { "-edge" } else { "" };
        let scope = if self.scoped_direction { "-scopes" } else { "" };
        format!(
            "{}-{}-{direction}-{axis}{edge}{scope}",
            self.style, self.mode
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
        if let Some(radius) = dimension("SHADCN_RADIUS")? {
            let mut tokens = theme.tokens.get_val();
            tokens.radius = radius;
            theme.tokens.set(tokens);
        }
        theme.motion.set(
            if std::env::var_os("SHADCN_CAPTURE").is_some()
                && std::env::var_os("SHADCN_ANIMATE").is_none()
            {
                MotionPolicy::Instant
            } else {
                MotionPolicy::Animated(Duration::from_millis(350))
            },
        );
        Ok(self.configure(ctx, &theme, &case)?)
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Navigation Menu".into(),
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
            AutomationScenario::new("native-navigation-menu")
                .step("Shared popup and routed links", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
