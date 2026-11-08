//! Actual native middle frames for source progress and consumer-authored surface properties.
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        props::{BorderRadius, BorderWidths},
        var::{StateCell, batch},
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[path = "progress_transition/capture.rs"]
mod capture;
#[component(hierarchy:progress {label {label_text} value})]
struct Case {
    #[child]
    progress: Progress,
    #[child]
    label: ProgressLabel,
    #[child]
    label_text: Text,
    #[child]
    value: ProgressValue,
}
impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        input: &StateCell<Option<f64>>,
        id: &str,
        position: (f32, f32),
        label: &str,
    ) -> anyhow::Result<()> {
        self.progress
            .configure(ctx, theme, input, ProgressProps::default())?;
        self.label.configure(ctx, theme)?;
        self.value
            .configure(ctx, theme, ProgressValueProps::default())?;
        self.label_text.text(label.to_owned());
        self.progress
            .position(absolute())
            .inset_left(px(position.0))
            .inset_top(px(position.1))
            .width(px(372.))
            .automation_id(id);
        self.progress.track.automation_id(format!("{id}-track"));
        self.progress
            .indicator
            .automation_id(format!("{id}-indicator"));
        Ok(())
    }
}
#[component(hierarchy:root {heading normal authored modern})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    normal: Case,
    #[child]
    authored: Case,
    #[child]
    modern: Case,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Progress · native style transitions".to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let value = StateCell::new(Some(40.));
        let width = StateCell::new(gfx_ui::lib::taffy::Dimension::length(72.));
        let color = StateCell::new(Color::RED);
        let radius = StateCell::new(BorderRadius::all(4.));
        let opacity = StateCell::new(1.);
        let border = StateCell::new(BorderWidths::all(2.));
        self.normal.configure(
            ctx,
            &theme,
            &value,
            "default",
            (24., 92.),
            "Controlled value",
        )?;
        self.authored.configure(
            ctx,
            &theme,
            &value,
            "authored",
            (444., 92.),
            "Consumer-owned styles",
        )?;
        self.modern.configure(
            ctx,
            &theme,
            &value,
            "modern",
            (24., 196.),
            "Modern color syntax",
        )?;
        for case in [&mut self.authored, &mut self.modern] {
            case.progress.track.height(px(32.));
            case.progress.indicator.width(&width).height(px(20.));
            case.progress
                .indicator
                .root
                .surface_mut()
                .color(&color)
                .border_radius(&radius)
                .opacity(&opacity)
                .border_widths(&border)
                .border_color(Color::rgb(90, 90, 90));
        }
        self.modern
            .progress
            .indicator
            .root
            .surface_mut()
            .color_in(&color, gfx_ui::motion::StyleColorSpace::Oklab);
        let advance = Command::new(
            "progress-transition.advance",
            "Update controlled values and consumer styles",
            move |_| {
                batch(|| {
                    value.set(Some(80.));
                    width.set(gfx_ui::lib::taffy::Dimension::length(180.));
                    color.set(Color::BLUE);
                    radius.set(BorderRadius::all(8.));
                    opacity.set(0.6);
                    border.set(BorderWidths::all(6.));
                });
                Ok(())
            },
        );
        let owners = [
            self.normal.progress.indicator.id(),
            self.authored.progress.indicator.id(),
            self.modern.progress.indicator.id(),
        ];
        let mut commands = vec![advance];
        for (index, time) in [0., 37.5, 75., 112.5, 150.].into_iter().enumerate() {
            commands.push(Command::new(
                format!("progress-transition.seek{index}"),
                "Seek actual native style bindings",
                move |event| {
                    let ctx = event.build_context()?;
                    ctx.motion_manager.update_animations()?;
                    for owner in owners {
                        for id in ctx.motion_manager.get_component_animations(&owner) {
                            ctx.motion_manager.pause_animation(id);
                        }
                        ctx.motion_manager.seek_component_animations(
                            &owner,
                            Duration::from_secs_f64(time / 1000.),
                        )?;
                    }
                    ctx.motion_manager.update_animations()?;
                    Ok(())
                },
            ));
        }
        let owner = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Progress style transitions".into(),
        width: 840,
        height: 300,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("progress-transition").step(
                "Source and consumer transitions use native property drivers",
                capture::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
