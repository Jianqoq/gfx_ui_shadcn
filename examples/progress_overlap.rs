//! Native pointer and solid-pixel counterpart of reference/progress-overlap.tsx.
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        props::BorderRadius,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    progress::ProgressProps,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[path = "../tests/support/progress.rs"]
mod scene;

#[component(hierarchy:root {case},prepare:prepare)]
struct Page {
    #[child]
    root: Rect,
    #[child]
    case: scene::Case,
    #[default(StateCell::new(0))]
    layer: StateCell<i32>,
}
fn profile() -> (Mode, Style, String) {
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
    (
        mode,
        style,
        format!(
            "{}-{}",
            if style == Style::Vega { "vega" } else { "nova" },
            if mode == Mode::Dark { "dark" } else { "light" }
        ),
    )
}
impl Page {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.case.label.paint_layer(self.layer.get_val());
        Ok(())
    }
}
impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style, _) = profile();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("report");
        self.case.configure(
            ctx,
            &theme,
            &StateCell::new(Some(50.)),
            ProgressProps::default(),
            "Overlay",
            false,
        )?;
        self.case
            .position(absolute())
            .inset_left(px(20.))
            .inset_top(px(20.))
            .width(px(300.))
            .height(px(40.))
            .gap(px(0.));
        self.case
            .label
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(300.))
            .height(px(40.));
        self.case.label_text.visible(false);
        self.case
            .progress
            .track
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .height(px(40.));
        self.case
            .label
            .root
            .surface_mut()
            .color(Color::rgb(37, 99, 235));
        self.case
            .progress
            .track
            .root
            .surface_mut()
            .color(Color::rgb(22, 163, 74))
            .border_radius(BorderRadius::all(0.));
        self.case
            .progress
            .indicator
            .root
            .surface_mut()
            .color(Color::rgb(245, 158, 11))
            .border_radius(BorderRadius::all(0.));
        let report = State::new(String::new());
        self.root.semantic_value(&report);
        for (part, name) in [
            (self.case.label.root.as_mut(), "progress-label"),
            (self.case.progress.track.root.as_mut(), "progress-track"),
            (
                self.case.progress.indicator.root.as_mut(),
                "progress-indicator",
            ),
        ] {
            let report = report.clone();
            part.on_clicked(ctx, MouseButton::Left, move |_| {
                report.set(name.into());
                Ok(())
            });
        }
        let layer = self.layer.clone();
        self.root.register_command(
            ctx,
            &Command::new(
                "progress-overlap.advance",
                "Change caller layer",
                move |event| {
                    layer.set(1 - layer.get_val());
                    report.set(String::new());
                    event.request_redraw();
                    Ok(())
                },
            ),
        )?;
        Ok(())
    }
}
async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let (_, _, name) = profile();
    let mut phases = Vec::new();
    for phase in 0..4 {
        if phase > 0 {
            ui.invoke_command("progress-overlap.advance").await?;
        }
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let image = ui.screenshot_full().await?;
        image.save(format!(
            "artifacts/native-progress-overlap-{name}-{phase}.png"
        ))?;
        let expected = if phase % 2 == 1 {
            ["progress-label", "progress-label"]
        } else {
            ["progress-indicator", "progress-track"]
        };
        let colors = if phase % 2 == 1 {
            [[37, 99, 235]; 2]
        } else {
            [[245, 158, 11], [22, 163, 74]]
        };
        let mut hits = Vec::new();
        for (index, x) in [40., 240.].into_iter().enumerate() {
            let scale = f64::from(image.width()) / 360.;
            let px = (x * scale).floor() as usize;
            let py = (40. * scale).floor() as usize;
            let offset = (py * image.width() as usize + px) * 4;
            let pixel = &image.rgba8()[offset..offset + 3];
            anyhow::ensure!(
                pixel
                    .iter()
                    .zip(colors[index])
                    .all(|(&a, b)| a.abs_diff(b) <= 1),
                "{name}/{phase}: pixel at {x},40 is {pixel:?}, expected {:?}",
                colors[index]
            );
            ui.click((x as f32, 40.), MouseButton::Left).await?;
            let value = ui.find_by_id("report").await?.snapshot().await?.value;
            anyhow::ensure!(
                value == Some(AutomationValue::Text(expected[index].into())),
                "{name}/{phase}: pointer {x},40 expected {}, got {value:?}",
                expected[index]
            );
            hits.push(
                serde_json::json!({"point":{"x":x,"y":40},"slot":expected[index],"pixel":pixel}),
            );
        }
        phases.push(serde_json::json!({"phase":phase,"hits":hits}));
    }
    std::fs::write(
        format!("artifacts/native-progress-overlap-{name}.json"),
        serde_json::to_string_pretty(&serde_json::json!({"profile":name,"phases":phases}))?,
    )?;
    println!(
        "Native Progress overlap {name}: 4 phases, 8 real pointer targets and 8 solid pixels passed"
    );
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Progress root overlap".into(),
        width: 360,
        height: 80,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("progress-overlap")
            .step("Source-appended Track and caller peer layers", verify),
    );
    AppRunner::new(Demo { window }).run(())
}
