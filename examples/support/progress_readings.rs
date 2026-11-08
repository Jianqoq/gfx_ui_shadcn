//! Actual native source-reading matrices. Each binary supplies its independent frozen dataset.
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
#[derive(Clone, Copy)]
pub struct Profile {
    pub name: &'static str,
    pub heading: &'static str,
    pub cases: &'static str,
    pub rows: usize,
    pub height: u32,
    pub unnamed: bool,
}
fn number(value: &serde_json::Value) -> Option<f64> {
    match value {
        serde_json::Value::Null => None,
        serde_json::Value::String(text) => Some(match text.as_str() {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.,
            other => panic!("unexpected source number: {other}"),
        }),
        value => value.as_f64(),
    }
}
fn cases(profile: Profile) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut cases: Vec<serde_json::Value> = serde_json::from_str(profile.cases)?;
    if profile.unnamed {
        cases.push(serde_json::json!({"id":"unnamed","value":45,"min":0,"max":100}));
    }
    Ok(cases)
}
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
fn configure_root(
    root: &mut Progress,
    ctx: &mut BuildContext,
    theme: &Theme,
    item: &serde_json::Value,
    index: usize,
    profile: Profile,
) -> gfx_ui::errors::Result<()> {
    let id = item["id"].as_str().unwrap();
    root.configure(
        ctx,
        theme,
        &StateCell::new(number(&item["value"])),
        ProgressProps {
            min: number(&item["min"]).unwrap(),
            max: number(&item["max"]).unwrap(),
            ..Default::default()
        },
    )?;
    root.position(absolute())
        .inset_left(px(24. + 420. * (index / profile.rows) as f32))
        .inset_top(px(72. + 68. * (index % profile.rows) as f32))
        .width(px(372.))
        .automation_id(id);
    root.track.automation_id(format!("{id}-track"));
    root.indicator.automation_id(format!("{id}-indicator"));
    Ok(())
}
impl WidgetInit for Scene {
    type Args<'a> = Profile;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Profile) -> anyhow::Result<()> {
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
            .text(profile.heading.to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        self.rows.width(pct(100.)).height(pct(100.));
        for (index, item) in cases(profile)?.into_iter().enumerate() {
            let theme = theme.clone();
            if item["id"] == "unnamed" {
                // The official case has no authored Label/Value: mount the real bare root.
                self.rows
                    .handle()
                    .push_with::<Progress, _>(move |root, ctx| {
                        configure_root(root, ctx, &theme, &item, index, profile)
                    })?;
            } else {
                self.rows
                    .handle()
                    .push_with::<ReadingRow, _>(move |row, ctx| {
                        configure_root(&mut row.progress, ctx, &theme, &item, index, profile)?;
                        row.label.configure(ctx, &theme)?;
                        row.label_text.text(item["id"].as_str().unwrap().to_owned());
                        row.value
                            .configure(ctx, &theme, ProgressValueProps::default())?;
                        Ok(())
                    })?;
            }
        }
        Ok(())
    }
}
async fn capture(ui: UiAutomation, profile: Profile) -> anyhow::Result<()> {
    let cases = cases(profile)?;
    ui.wait_for_id(cases[0]["id"].as_str().unwrap())
        .visible()
        .await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = format!("{}-{style}-{mode}", profile.name);
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-{name}.png"))?;
    let mut rows = Vec::new();
    for item in cases {
        let id = item["id"].as_str().unwrap();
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
        format!("artifacts/native-{name}.json"),
        serde_json::to_string_pretty(&serde_json::json!({"style":style,"mode":mode,"rows":rows}))?,
    )?;
    Ok(())
}
#[app(hierarchy:window,args:Profile)]
struct Demo {
    window: Window<Scene>,
}
pub fn launch(profile: Profile) -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: profile.heading.into(),
        width: 840,
        height: profile.height,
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
            AutomationScenario::new(profile.name)
                .step("Source readings and native indicator geometry", move |ui| {
                    capture(ui, profile)
                }),
        );
    }
    AppRunner::new(Demo { window }).run(profile)
}
