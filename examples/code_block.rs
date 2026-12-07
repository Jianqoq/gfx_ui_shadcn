//! Run the pinned Code Block fixtures in a native window.
#[path = "code_block/capture.rs"]
mod capture;
#[path = "code_block/nested.rs"]
mod nested;
#[path = "code_block/rail_capture.rs"]
mod rail_capture;
#[path = "code_block/scene.rs"]
mod scene;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        macros::app,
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
            kind: std::env::var("SHADCN_CASE").unwrap_or_else(|_| "plain".into()),
        }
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
        format!("{}-{}-{}", self.style, self.mode, self.kind)
    }

    fn rail_capture(&self) -> bool {
        std::env::var_os("SHADCN_TEST_CODE_RAIL").is_some()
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

#[app(hierarchy:window,args:())]
struct NestedDemo {
    window: Window<nested::Scene>,
}

fn fixture_window<W: Widget + WidgetInit + 'static>() -> Window<W> {
    Window::new(WindowConfig {
        title: "shadcn/ui - Code Block".into(),
        width: 520,
        height: 390,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
}

fn main() -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_TEST_CODE_NESTED").is_some() {
        let window = fixture_window().spawn_automation_test(
            1,
            AutomationScenario::new("nested-native-code-block")
                .step("Select through nested scrollports", nested::run),
        );
        std::fs::create_dir_all("artifacts")?;
        return AppRunner::new(NestedDemo { window }).run(());
    }
    let mut window = fixture_window();
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-code-block")
                .step("Use native Code Block", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
