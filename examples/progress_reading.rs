//! Actual native Progress readings; the browser oracle authors the same values and geometry.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::StateCell,
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[component(hierarchy:progress {label {label_text} value})]
struct ReadingRow {
    #[child]
    progress: Progress,
    #[child]
    label: ProgressLabel,
    #[child]
    label_text: Text,
    #[child]
    value: ProgressValue,
}

#[component(hierarchy:root {heading rows})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    rows: DynChildren,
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
            .text("Progress · source readings".to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        self.rows.width(pct(100.)).height(pct(100.));
        let mut cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../tests/fixtures/progress-reading-cases.json"
        ))?;
        cases.push(serde_json::json!({"id":"unnamed","value":45,"min":0,"max":100}));
        for (index, case) in cases.into_iter().enumerate() {
            let theme = theme.clone();
            self.rows
                .handle()
                .push_with::<ReadingRow, _>(move |row, ctx| {
                    let id = case["id"].as_str().unwrap();
                    let value = match &case["value"] {
                        serde_json::Value::Null => None,
                        serde_json::Value::String(text) => Some(match text.as_str() {
                            "NaN" => f64::NAN,
                            "Infinity" => f64::INFINITY,
                            "-Infinity" => f64::NEG_INFINITY,
                            _ => unreachable!(),
                        }),
                        value => value.as_f64(),
                    };
                    row.progress.configure(
                        ctx,
                        &theme,
                        &StateCell::new(value),
                        ProgressProps {
                            min: case["min"].as_f64().unwrap(),
                            max: case["max"].as_f64().unwrap(),
                            ..Default::default()
                        },
                    )?;
                    row.label.configure(ctx, &theme)?;
                    row.label_text.text(id.to_owned());
                    row.label.visible(id != "unnamed");
                    row.value
                        .configure(ctx, &theme, ProgressValueProps::default())?;
                    row.value.visible(id != "unnamed");
                    row.progress
                        .position(absolute())
                        .inset_left(px(24. + 420. * (index / 7) as f32))
                        .inset_top(px(72. + 68. * (index % 7) as f32))
                        .width(px(372.))
                        .automation_id(id);
                    row.progress.track.root.automation_id(format!("{id}-track"));
                    row.progress
                        .indicator
                        .root
                        .automation_id(format!("{id}-indicator"));
                    Ok(())
                })?;
        }
        Ok(())
    }
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("offset-middle").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = format!("{style}-{mode}");
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-progress-reading-{name}.png"))?;
    let mut cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../tests/fixtures/progress-reading-cases.json"
    ))?;
    cases.push(serde_json::json!({"id":"unnamed"}));
    let mut rows = Vec::new();
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let mut row = serde_json::json!({"id":id});
        for (key, suffix) in [
            ("box", ""),
            ("track", "-track"),
            ("indicator", "-indicator"),
        ] {
            let snapshot = ui
                .find_by_id(format!("{id}{suffix}"))
                .await?
                .snapshot()
                .await?;
            let b = snapshot.bounds;
            row[key] = serde_json::json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
            if key == "box" {
                row["owner"] = serde_json::json!(format!("{:?}", snapshot.id));
            }
        }
        rows.push(row);
    }
    std::fs::write(
        format!("artifacts/native-progress-reading-{name}.json"),
        serde_json::to_string_pretty(&serde_json::json!({"style":style,"mode":mode,"rows":rows}))?,
    )?;
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Progress source values".into(),
        width: 840,
        height: 600,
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
            AutomationScenario::new("progress-reading")
                .step("Source values and indicator geometry", run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
