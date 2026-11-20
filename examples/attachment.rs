//! Actual-window Attachment variants, overflow, generated boxes and custom-root activation.
#[path = "attachment/authored_outline_capture.rs"]
mod authored_outline_capture;
#[path = "attachment/capture.rs"]
mod capture;
#[path = "support/attachment_fixture.rs"]
mod fixture;
#[path = "attachment/group_focus_capture.rs"]
mod group_focus_capture;
#[path = "attachment/image_capture.rs"]
mod image_capture;
#[path = "attachment/spinner_capture.rs"]
mod spinner_capture;
#[path = "attachment/svg_capture.rs"]
mod svg_capture;
#[path = "attachment/wheel_capture.rs"]
mod wheel_capture;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        macros::app,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
fn choice() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}
impl WidgetInit for fixture::Case {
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
        // The baseline browser capture uses reduced motion. The title fixture samples the
        // running timeline separately, so idle waits here remain meaningful.
        if std::env::var_os("SHADCN_CAPTURE").is_some()
            || fixture::captures_image_lifecycle()
            || wheel_capture::enabled()
            || authored_outline_capture::recipe().is_some()
            || group_focus_capture::direction().is_some()
            || fixture::svg_composition().is_some()
            || fixture::spinner_composition().is_some()
        {
            theme
                .motion
                .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
        }
        if let Some(recipe) = authored_outline_capture::recipe() {
            self.configure_surface(ctx, &theme)?;
            authored_outline_capture::configure(&self.root, &theme, recipe)
        } else if let Some(direction) = group_focus_capture::direction() {
            self.configure_surface(ctx, &theme)?;
            group_focus_capture::configure(&self.root, &theme, direction)
        } else {
            self.configure(ctx, &theme)
        }
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Case>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Attachment".into(),
        width: 900,
        height: 900,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if let Some(direction) = group_focus_capture::direction() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment-transformed-focus")
                .step("Reveal the presented descendant on Tab", move |ui| {
                    group_focus_capture::run(ui, direction)
                }),
        );
    } else if let Some(recipe) = authored_outline_capture::recipe() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment-authored-outline").step(
                "Match visible pixels across authored child paint layers",
                move |ui| authored_outline_capture::run(ui, recipe),
            ),
        );
    } else if wheel_capture::enabled() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment-wheel").step(
                "Present the continuous wheel trajectory",
                wheel_capture::run,
            ),
        );
    } else if fixture::captures_image_lifecycle() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment-image").step(
                "Preserve an Attachment image across loading states",
                image_capture::run,
            ),
        );
    } else if let Some(composition) = fixture::spinner_composition() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment-spinner")
                .step("Preserve the direct-child Spinner size rule", move |ui| {
                    spinner_capture::run(ui, composition)
                }),
        );
    } else if let Some(composition) = fixture::svg_composition() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment-svg")
                .step("Match actual SVG geometry and inherited color", move |ui| {
                    svg_capture::run(ui, composition)
                }),
        );
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-attachment")
                .step("Attachment variants and native activation", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
