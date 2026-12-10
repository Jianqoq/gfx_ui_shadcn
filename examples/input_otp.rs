//! Real native Input OTP window and capture scenario.
#[path = "input_otp/capture.rs"]
mod capture;
#[path = "input_otp/scene.rs"]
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

fn choice() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".to_owned()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned()),
    )
}

impl WidgetInit for scene::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = choice();
        let theme = Theme::new(
            if mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        if std::env::var_os("SHADCN_CAPTURE").is_some()
            || std::env::var_os("SHADCN_OTP_IME").is_some()
        {
            theme.motion.set(MotionPolicy::Instant);
        }
        self.configure(ctx, &theme)
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}

fn main() -> anyhow::Result<()> {
    let capture = std::env::var_os("SHADCN_CAPTURE").is_some();
    let ime = std::env::var_os("SHADCN_OTP_IME").is_some();
    #[cfg(not(feature = "native-window-tests"))]
    anyhow::ensure!(
        !capture,
        "Input OTP capture requires the native-window-tests feature"
    );
    #[cfg(feature = "native-window-tests")]
    let _isolated_clipboard = capture
        .then(gfx_ui_shadcn::gfx_ui::testing::TextClipboardIsolation::install)
        .transpose()?;
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Input OTP".into(),
        width: 600,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if ime {
        std::fs::create_dir_all("artifacts/input-otp-ime")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-input-otp-ime").step(
                "Input OTP native composition and projected slots",
                capture::run_ime,
            ),
        );
    } else if capture {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-input-otp").step(
                "Input OTP native keyboard, paste, selection and form",
                capture::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
