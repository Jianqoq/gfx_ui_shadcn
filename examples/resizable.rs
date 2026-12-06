//! Actual native-window Resizable demonstration and browser-comparison scenario.
#[path = "resizable/capture.rs"]
mod capture;
#[path = "resizable/cursor.rs"]
mod cursor;
#[path = "resizable/scene.rs"]
mod scene;

use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
    },
    resizable::ResizableOrientation,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

struct Case {
    style: String,
    mode: String,
    direction: Direction,
    orientation: ResizableOrientation,
    edges: bool,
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
                ResizableOrientation::Vertical
            } else {
                ResizableOrientation::Horizontal
            },
            edges: std::env::var("SHADCN_EDGES").as_deref() == Ok("true"),
        }
    }
    fn axis(&self) -> &'static str {
        if self.orientation == ResizableOrientation::Horizontal {
            "horizontal"
        } else {
            "vertical"
        }
    }
    fn key(&self) -> String {
        let direction = if self.direction == Direction::Rtl {
            "rtl"
        } else {
            "ltr"
        };
        let edges = if self.edges { "-edges" } else { "" };
        format!(
            "{}-{}-{direction}-{}{edges}",
            self.style,
            self.mode,
            self.axis()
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
        self.configure(ctx, &theme, &case)
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Resizable".into(),
        width: 640,
        height: 360,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_RESIZABLE_CURSOR").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-resizable-cursor")
                .step("Check captured and idle cursors", cursor::run),
        );
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-resizable").step("Resize panes", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
