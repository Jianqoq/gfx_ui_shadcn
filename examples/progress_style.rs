//! Actual native Progress user styles and universal border defaults.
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
        props::BorderWidths,
        var::StateCell,
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "progress_style/capture.rs"]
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
        value: f64,
    ) -> anyhow::Result<()> {
        self.progress.configure(
            ctx,
            theme,
            &StateCell::new(Some(value)),
            ProgressProps::default(),
        )?;
        self.label.configure(ctx, theme)?;
        self.value
            .configure(ctx, theme, ProgressValueProps::default())?;
        Ok(())
    }
    fn apply_styles(
        &mut self,
        widths: &StateCell<BorderWidths>,
        id: &str,
        color: Option<Color>,
    ) -> Vec<(String, gfx_ui::ids::ElementId)> {
        self.progress.width(px(640.)).height(px(92.)).pad(px(12.));
        self.label.width(px(180.)).height(px(24.));
        self.label_text.text(
            if color.is_some() {
                "Caller color"
            } else {
                "Theme border"
            }
            .to_owned(),
        );
        self.value.width(px(80.)).height(px(24.));
        self.progress.track.height(px(24.));
        self.progress.indicator.height(px(16.));
        let mut nodes = Vec::new();
        for (part, suffix) in [
            (self.progress.root.as_mut(), "root"),
            (self.label.root.as_mut(), "label"),
            (self.value.root.as_mut(), "value"),
            (self.progress.track.root.as_mut(), "track"),
            (self.progress.indicator.root.as_mut(), "indicator"),
        ] {
            let name = format!("{id}-{suffix}");
            part.automation_id(name.clone());
            nodes.push((name, part.id()));
            part.surface_mut().border_widths(widths);
            if let Some(color) = color {
                part.surface_mut().border_color(color);
            }
        }
        nodes
    }
}
#[component(hierarchy:root {heading themed custom})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    themed: Case,
    #[child]
    custom: Case,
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
        let initial = Theme::new(mode, style);
        let theme = Theme::new(mode, style);
        let mut tokens = theme.tokens.get_val();
        tokens.border = Color::rgb(80, 110, 140);
        theme.tokens.set(tokens);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(24.))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Progress · consumer borders".to_owned())
            .font_size(16.)
            .line_height(24.);
        let widths = StateCell::new(BorderWidths::all(0.));
        self.themed.configure(ctx, &initial, 40.)?;
        self.custom.configure(ctx, &initial, 40.)?;
        let mut nodes = self.themed.apply_styles(&widths, "theme", None);
        nodes.extend(
            self.custom
                .apply_styles(&widths, "custom", Some(Color::rgb(190, 90, 40))),
        );
        // Rebinding a controller/theme must retain all consumer-authored primitive declarations.
        self.themed.configure(ctx, &theme, 75.)?;
        self.custom.configure(ctx, &theme, 75.)?;
        let show = Command::new(
            "progress-style.width",
            "Add consumer border widths",
            move |_| {
                widths.set(BorderWidths::all(2.));
                Ok(())
            },
        );
        let palette = theme.tokens.clone();
        let recolor = Command::new(
            "progress-style.recolor",
            "Update the theme border token",
            move |_| {
                let mut tokens = palette.get_val();
                tokens.border = Color::rgb(40, 150, 100);
                palette.set(tokens);
                Ok(())
            },
        );
        let measure = Command::new(
            "progress-style.measure",
            "Read actual native part bounds",
            move |event| {
                let mut rows = Vec::new();
                for (id, node) in &nodes {
                    let (x, y) = event
                        .global_pos(*node)
                        .ok_or_else(|| anyhow::anyhow!("missing native position: {id}"))?;
                    let (width, height) = event.size(*node)?;
                    rows.push(serde_json::json!({"id":id,"owner":format!("{node:?}"),"box":{"x":x,"y":y,"width":width,"height":height}}));
                }
                std::fs::write(
                    "artifacts/progress-style-boxes.json",
                    serde_json::to_string(&rows)?,
                )?;
                Ok(())
            },
        );
        let owner = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &show)?;
            ctx.register_command(owner, &recolor)?;
            ctx.register_command(owner, &measure)?;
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
        title: "Native Progress consumer borders".into(),
        width: 688,
        height: 328,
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
            AutomationScenario::new("progress-style").step(
                "Universal defaults, live theme and consumer overrides",
                capture::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
