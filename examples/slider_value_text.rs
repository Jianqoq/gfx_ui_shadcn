//! Actual native windows for the official default-decimal Slider value-text cases.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, AutomationSelector, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::State,
    },
    slider::{
        NumberLocale, Slider, SliderContext, SliderEvents, SliderProps, SliderScale, SliderState,
        SliderValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{cell::Cell, rc::Rc, time::Duration};

fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "range".into()),
    )
}

#[component(hierarchy:root {slider status}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    slider: Slider,
    #[child]
    status: Rect,
    #[default(SliderState::default())]
    state: SliderState,
    #[default(None)]
    report: Option<SliderContext>,
    #[default(Rc::new(Cell::new(0)))]
    changes: Rc<Cell<usize>>,
    #[default(State::new(String::new()))]
    status_value: State<String>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(report) = &self.report {
            let snapshot = report.snapshot()?;
            let raw = match &snapshot.value {
                SliderValue::Scalar(value) => std::slice::from_ref(value),
                SliderValue::Array(values) => values,
            };
            self.status_value.set_if_changed(json!({
                "raw_bits": raw.iter().map(|value| format!("{:016x}", value.to_bits())).collect::<Vec<_>>(),
                "entries": report.form_snapshot(Some("allocation"))?.entries,
                "events": self.changes.get(),
            }).to_string());
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = choice();
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../tests/fixtures/slider-value-text-cases.json"
        ))?;
        let spec = cases
            .iter()
            .find(|case| case["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown Slider case {name}"))?;
        anyhow::ensure!(
            (spec.get("format").is_none()
                || (spec["value"]
                    .as_array()
                    .is_some_and(|value| value.len() == 2)
                    && spec["format"]
                        .as_object()
                        .is_some_and(|format| format.is_empty())))
                && spec.get("error").is_none(),
            "This window covers default decimal value text; explicit format/error cases use separate gates"
        );
        let value = if let Some(value) = spec["value"].as_f64() {
            SliderValue::Scalar(value)
        } else {
            SliderValue::Array(
                spec["value"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|value| value.as_f64().unwrap())
                    .collect(),
            )
        };
        self.state = SliderState::controlled(State::new(value));
        self.state.scale.set(SliderScale {
            min: spec["min"].as_f64().unwrap_or(0.),
            max: spec["max"].as_f64().unwrap_or(100.),
            step: spec["step"].as_f64().unwrap_or(0.001),
            ..Default::default()
        });
        let locale = if let Some(locales) = spec["locale"].as_array() {
            NumberLocale::new(locales.iter().map(|tag| tag.as_str().unwrap()))
        } else {
            NumberLocale::from(spec["locale"].as_str().unwrap_or("en-US"))
        };
        self.state.locale.set(locale.clone());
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
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let changes = self.changes.clone();
        let commits = self.changes.clone();
        self.slider.configure(
            ctx,
            &theme,
            &self.state,
            SliderProps::default(),
            SliderEvents {
                on_value_change: Some(Rc::new(move |_| {
                    changes.set(changes.get() + 1);
                    Ok(ChangeDecision::Accept)
                })),
                on_value_committed: Some(Rc::new(move |_| {
                    commits.set(commits.get() + 1);
                    Ok(())
                })),
            },
        )?;
        self.slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(px(320.))
            .automation_id("slider");
        self.report = Some(self.slider.context());
        self.status
            .width(px(1.))
            .height(px(1.))
            .color(gfx_ui::Color::TRANSPARENT)
            .automation_id("status")
            .semantic_value(&self.status_value);
        let state = self.state.clone();
        let owner = self.root.id();
        let changed_locale = if locale.locales() == ["de-DE"] {
            "ar-EG"
        } else {
            "de-DE"
        };
        let command = Command::new("slider.locale", "Change the numeric language", move |_| {
            state.locale.set(changed_locale.into());
            Ok(())
        });
        self.root.on_mounted(ctx, move |event| {
            event.build_context()?.register_command(owner, &command)?;
            Ok(())
        });
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let prefix = format!("artifacts/native-slider-value-text-{style}-{mode}-{name}");
    ui.wait_for_id("slider").visible().await?;
    ui.move_mouse((580., 220.)).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let initial = ui.semantics_snapshot().await?;
    if initial
        .nodes
        .iter()
        .any(|node| node.role == SemanticRole::Slider)
    {
        ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(0))
            .await?
            .focus()
            .await?;
    }
    let mut phases = Vec::new();
    for op in ["initial", "locale"] {
        if op == "locale" {
            ui.invoke_command("slider.locale").await?;
        }
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot
            .unique_node_by_automation_id("status")
            .ok_or_else(|| anyhow::anyhow!("Missing native status"))?;
        let Some(AutomationValue::Text(text)) = &status.value else {
            anyhow::bail!("Missing native reading")
        };
        let mut state: Value = serde_json::from_str(text)?;
        let root = snapshot
            .unique_node_by_automation_id("slider")
            .unwrap()
            .bounds;
        state["root"] = json!({"x":root.x,"y":root.y,"width":root.width,"height":root.height});
        state["thumbs"] = Value::Array(snapshot.nodes.iter().filter(|node| node.role == SemanticRole::Slider)
            .map(|node| {
                let bounds = node.bounds;
                json!({
                    "id":format!("{:?}", node.id),
                    "value":match &node.value {Some(AutomationValue::Number(value)) => Some(*value), _ => None},
                    "text":node.value_text,
                    "value_settable":node.value_settable,
                    "focused":node.focused,
                    "box":{"x":bounds.x,"y":bounds.y,"width":bounds.width,"height":bounds.height},
                })
            }).collect());
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"state":state,"frame":frame}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_vec_pretty(&json!({
            "style":style,"mode":mode,"name":name,"phases":phases,
            "capture_completed":true,"full_component_parity":false,
            "reference_sha256":format!("{:x}", Sha256::digest(include_bytes!("../tests/fixtures/slider-value-text-browser.json"))),
            "native_executable_sha256":format!("{:x}", Sha256::digest(std::fs::read(std::env::current_exe()?)?)),
        }))?,
    )?;
    println!("Two real native readable-value states: {style}/{mode}/{name}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Slider readable values".into(),
        width: 600,
        height: 240,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("slider-value-text")
                .step("Compare retained readable values", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
