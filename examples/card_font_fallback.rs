//! Capture the actual glyph fonts used in a native Card.

use anyhow::Context;
use gfx_ui_shadcn::{
    card::{Card, CardDescription, CardHeader, CardProps, CardSectionProps, CardTitle},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::TextStyle,
        var::State,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path, time::Duration};

const CASES: &str = include_str!("../tests/fixtures/card-font-fallback-cases.json");

#[component(hierarchy:root { card { header { title {heading} description {copy} } } },after_prepare:record_fonts)]
struct Scene {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Text,
    #[child]
    description: CardDescription,
    #[child]
    copy: Text,
    #[default(State::new(String::new()))]
    metrics: State<String>,
}

#[derive(Clone)]
struct Sample {
    language: String,
    locale_mode: LocaleMode,
    style: String,
    mode: String,
    id: String,
    text: String,
    direction: LayoutDirection,
}
#[derive(Clone, Copy)]
enum LocaleMode {
    Platform,
    Document,
    Subtree,
    Japanese,
}

impl LocaleMode {
    fn from_environment() -> anyhow::Result<Self> {
        match std::env::var("SHADCN_CARD_FONT_NATIVE_LOCALE").as_deref() {
            Ok("case") => Ok(Self::Document),
            Ok("subtree") => Ok(Self::Subtree),
            Ok("ja") => Ok(Self::Japanese),
            Err(std::env::VarError::NotPresent) => Ok(Self::Platform),
            _ => anyhow::bail!("expected case, subtree or ja for the Card font locale control"),
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            Self::Platform => "native",
            Self::Document => "native-document-locale",
            Self::Subtree => "native-subtree",
            Self::Japanese => "native-ja-locale",
        }
    }
}

impl Sample {
    fn from_environment() -> anyhow::Result<Self> {
        let id = std::env::var("SHADCN_CARD_FONT_CASE").unwrap_or_else(|_| "latin".into());
        let cases: Vec<Value> = serde_json::from_str(CASES)?;
        let case = cases
            .iter()
            .find(|case| case["id"] == id)
            .context("known Card font sample")?;
        Ok(Self {
            language: case["lang"]
                .as_str()
                .context("Card font sample language")?
                .to_owned(),
            locale_mode: LocaleMode::from_environment()?,
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            id,
            text: case["text"]
                .as_str()
                .context("Card font sample text")?
                .to_owned(),
            direction: if case["direction"] == "rtl" {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            },
        })
    }

    fn requested_locale(&self) -> Option<&str> {
        match self.locale_mode {
            LocaleMode::Platform => None,
            LocaleMode::Document => Some(&self.language),
            LocaleMode::Subtree => Some("en-US"),
            LocaleMode::Japanese => Some("ja-JP"),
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
}

impl WidgetInit for Scene {
    type Args<'a> = Sample;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, sample: Sample) -> anyhow::Result<()> {
        let theme = sample.theme();
        theme.provide_window_text_style(ctx)?;
        self.root.configure(ctx, sample.direction)?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .automation_id("font-metrics")
            .semantic_value(&self.metrics);
        self.root.root.color(theme.tokens.get_val().background);
        self.card.configure(ctx, &theme, CardProps::default())?;
        if matches!(sample.locale_mode, LocaleMode::Subtree) {
            ctx.provide_text_style(
                self.card.id(),
                TextStyle {
                    fallback_locale: Some(sample.language.as_str().into()),
                    ..Default::default()
                },
            )?;
        }
        self.header
            .configure(ctx, &theme, CardSectionProps::default())?;
        self.title.configure(ctx, &theme)?;
        self.description.configure(ctx, &theme)?;
        self.title.automation_id("title");
        self.description.automation_id("description");
        self.heading.text(sample.text.clone());
        self.copy.text(sample.text);
        Ok(())
    }
}

impl Scene {
    fn record_fonts(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let rows = [("title", &self.heading), ("description", &self.copy)].map(|(part, text)| {
            let buffer = text.get_buffer();
            let mut counts = BTreeMap::new();
            let mut advance: f32 = 0.;
            let mut missing = 0;
            for run in buffer.layout_runs() {
                advance = advance.max(run.line_w);
                for glyph in run.glyphs {
                    if glyph.glyph_id == 0 {
                        missing += 1;
                    }
                    if let Some(face) = ctx.font_system.db().face(glyph.font_id) {
                        *counts
                            .entry((&face.families[0].0, &face.post_script_name, glyph.font_weight.0))
                            .or_insert(0) += 1;
                    }
                }
            }
            let fonts: Vec<_> = counts.into_iter().map(|((family, postscript, weight), glyphs)| {
                json!({ "family": family, "postscript": postscript, "weight": weight, "glyphs": glyphs })
            }).collect();
            json!({
                "part": part,
                "fonts": fonts,
                "fontSize": text.get_font_size(),
                "lineHeight": text.get_line_height(),
                "advance": advance,
                "missing": missing,
            })
        });
        self.metrics.set_if_changed(
            json!({ "locale": ctx.font_system.locale(), "rows": rows }).to_string(),
        );
        Ok(())
    }
}

async fn capture(ui: UiAutomation, sample: Sample) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let Some(AutomationValue::Text(metrics)) = snapshot
        .unique_node_by_automation_id("font-metrics")
        .and_then(|node| node.value.as_ref())
    else {
        anyhow::bail!("missing prepared Card font metrics");
    };
    let mut result: Value = serde_json::from_str(metrics)?;
    result["style"] = json!(sample.style);
    result["mode"] = json!(sample.mode);
    result["id"] = json!(sample.id);
    result["requestedLocale"] = json!(sample.requested_locale());
    if matches!(sample.locale_mode, LocaleMode::Subtree) {
        result["subtreeLocale"] = json!(sample.language);
    }
    for row in result["rows"].as_array_mut().context("native font rows")? {
        let part = row["part"].as_str().context("native Card part")?;
        let bounds = snapshot
            .unique_node_by_automation_id(part)
            .context("native Card part bounds")?
            .bounds;
        anyhow::ensure!(
            !row["fonts"]
                .as_array()
                .context("native glyph fonts")?
                .is_empty()
        );
        row["bounds"] = json!({
            "x": bounds.x,
            "y": bounds.y,
            "width": bounds.width,
            "height": bounds.height,
        });
    }
    let folder = Path::new("artifacts/card-font-fallback");
    std::fs::create_dir_all(folder)?;
    let name = format!(
        "{}-{}-{}-{}",
        sample.locale_mode.prefix(),
        sample.style,
        sample.mode,
        sample.id
    );
    std::fs::write(
        folder.join(format!("{name}.json")),
        serde_json::to_string_pretty(&result)?,
    )?;
    ui.screenshot_full()
        .await?
        .save(folder.join(format!("{name}.png")))?;
    println!("Native Card font fallback captured {name}");
    Ok(())
}

#[app(hierarchy:window,args:Sample)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let sample = Sample::from_environment()?;
    let scenario =
        AutomationScenario::new("card-font-fallback").step("Record resolved Card fonts", {
            let sample = sample.clone();
            move |ui| capture(ui, sample.clone())
        });
    let mut window = Window::new(WindowConfig {
        title: "Card font fallback capture".into(),
        width: 460,
        height: 190,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(1, scenario);
    if let Some(locale) = sample.requested_locale() {
        window = window.with_text_locale(locale);
    }
    AppRunner::new(Demo { window }).run(sample)
}
