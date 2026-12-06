//! Native capture of the installed Alert description at its viewport breakpoint.
use gfx_ui_shadcn::{
    alert::{Alert, AlertDescription, AlertProps, AlertState},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

const SOURCE: &str =
    "The alert description has enough text to wrap and needs to avoid a short ending.";

#[component(hierarchy:root {alert {description}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    alert: Alert,
    #[child]
    description: AlertDescription,
}

fn profile() -> (Style, Mode) {
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    };
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    (style, mode)
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = profile();
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .flex_direction(flex_column())
            .pad(px(24.0))
            .color(theme.tokens.get_val().background);
        self.alert
            .configure(&theme, &AlertState::default(), AlertProps::default())?;
        self.alert
            .width(px(if style == Style::Nova { 190.0 } else { 202.0 }));
        self.description
            .configure(ctx, self.alert.context(), SOURCE)?;
        self.description.automation_id("wrap-description");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let (style, mode) = profile();
    let style = if style == Style::Nova { "nova" } else { "vega" };
    let mode = if mode == Mode::Light { "light" } else { "dark" };
    let window = Window::new(WindowConfig {
        title: "Native Alert responsive wrapping".into(),
        width: 767,
        height: 220,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("alert-wrap").step(
            "Resize across the installed md breakpoint",
            move |ui| async move {
                std::fs::create_dir_all("artifacts")?;
                let description = ui.wait_for_id("wrap-description").visible().await?;
                let baseline = description.snapshot().await?;
                for (phase, width) in [("balance", 767), ("pretty", 768), ("restored", 767)] {
                    ui.resize_logical(width, 220).await?;
                    ui.wait_until_idle(Duration::from_secs(5)).await?;
                    let state = description.snapshot().await?;
                    assert_eq!(state.id, baseline.id);
                    assert_eq!(state.bounds, baseline.bounds);
                    let b = state.bounds;
                    assert_eq!((b.width, b.height), (168.0, 80.0));
                    ui.screenshot_logical((b.x.round() as u32, b.y.round() as u32, 168, 80))
                        .await?
                        .save(format!(
                            "artifacts/native-alert-wrap-{style}-{mode}-{phase}.png"
                        ))?;
                }
                Ok(())
            },
        ),
    );
    AppRunner::new(App { window }).run(())
}
