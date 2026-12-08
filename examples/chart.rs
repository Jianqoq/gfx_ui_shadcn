//! Native Chart example and release-mode acceptance against the pinned browser fixture.
#[path = "chart/case.rs"]
mod case;

use case::Case;
use gfx_ui_shadcn::{
    chart::ChartContainer,
    gfx_ui::{
        Brush,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::Display,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue},
        var::Derived,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
use serde_json::{Value, json};
use std::time::Duration;

#[component(hierarchy:root {chart})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    chart: ChartContainer,
}

impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let theme = case.theme();
        let tokens = theme.tokens.clone();
        self.root
            .display(Display::Block)
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .color(Derived::computed_eq([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().background)
            }));
        let (config, options) = case.chart()?;
        let style = self.chart.configure(&theme, config)?;
        self.chart.content.configure(ctx, &style, options)?;
        self.chart.root.automation_id("chart");
        self.chart.content.legend.root.automation_id("legend");
        self.chart.content.tooltip.content.root.automation_id("tip");
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let records: Vec<Value> = serde_json::from_reader(std::fs::File::open(format!(
        "artifacts/browser-chart-{}.json",
        case.profile,
    ))?)?;
    let reference = records
        .iter()
        .find(|record| record["kind"] == case.kind.as_str())
        .ok_or_else(|| anyhow::anyhow!("Missing browser reference for {}", case.kind))?;
    let image = |stage: &str| {
        format!(
            "artifacts/native-chart-{}-{}-{stage}.png",
            case.profile, case.kind
        )
    };
    let root = ui.wait_for_id("chart").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let bounds = root.snapshot().await?.bounds;
    let legend = if reference["idle"]["legend"].is_object() {
        Some(
            ui.wait_for_id("legend")
                .visible()
                .await?
                .snapshot()
                .await?
                .bounds,
        )
    } else {
        None
    };
    ui.screenshot_full().await?.save(image("idle"))?;

    let pointer = &reference["pointer"];
    ui.move_mouse((
        pointer[0].as_f64().unwrap() as f32,
        pointer[1].as_f64().unwrap() as f32,
    ))
    .await?;
    let tip = ui.wait_for_id("tip").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let tip_bounds = tip.snapshot().await?.bounds;
    ui.screenshot_full().await?.save(image("hover"))?;
    let text = tooltip_text(&ui).await?;
    let record = json!({
        "root": pack(bounds),
        "legend": legend.map(pack),
        "tooltip": pack(tip_bounds),
        "text": text,
    });
    std::fs::write(
        format!("artifacts/native-chart-{}-{}.json", case.profile, case.kind),
        serde_json::to_vec_pretty(&record)?,
    )?;
    if let Some(legend) = legend {
        near("legend", legend, &reference["idle"]["legend"], 0.52)?;
    }
    near("chart", bounds, &reference["idle"]["root"], 0.52)?;
    near("tooltip", tip_bounds, &reference["hover"]["tooltip"], 1.01)?;
    anyhow::ensure!(
        reference["hover"]["tooltip"]["text"] == text,
        "Tooltip text mismatch: {text:?}"
    );
    ui.move_mouse((4.0, 4.0)).await?;
    hidden(&ui).await?;
    if let Some(expected) = reference["keyboard"].as_array() {
        compare_keyboard(&ui, expected).await?;
        println!(
            "{} {}: pointer and Chromium keyboard states verified",
            case.profile, case.kind
        );
        return Ok(());
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("tip").visible().await?;
    let first = tooltip_text(&ui).await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let next = tooltip_text(&ui).await?;
    anyhow::ensure!(
        !first.is_empty() && !next.is_empty() && first != next,
        "ArrowRight did not select the next sample"
    );
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    hidden(&ui).await?;
    println!(
        "{} {}: chart, legend, pointer and keyboard verified",
        case.profile, case.kind
    );
    Ok(())
}

async fn compare_keyboard(ui: &UiAutomation, expected: &[Value]) -> anyhow::Result<()> {
    let actions = [
        ("focus", NamedKey::Tab),
        ("next", NamedKey::ArrowRight),
        ("escape", NamedKey::Escape),
        ("advance", NamedKey::ArrowRight),
        ("off", NamedKey::Enter),
        ("on", NamedKey::Enter),
    ];
    anyhow::ensure!(
        expected.len() == actions.len(),
        "Unexpected browser keyboard states"
    );
    for ((phase, key), reference) in actions.into_iter().zip(expected) {
        anyhow::ensure!(
            reference["phase"] == phase,
            "Expected {phase} browser state"
        );
        ui.press_key(Key::Named(key)).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        if let Some(expected) = reference["text"].as_str() {
            let actual = tooltip_text(ui).await?;
            anyhow::ensure!(
                actual == expected,
                "{phase}: native {actual:?}, browser {expected:?}"
            );
        } else {
            hidden(ui).await?;
        }
    }
    Ok(())
}

async fn tooltip_text(ui: &UiAutomation) -> anyhow::Result<String> {
    let snap = ui.semantics_snapshot().await?;
    Ok(snap
        .unique_node_by_automation_id("tip")
        .and_then(|node| match node.value.as_ref() {
            Some(AutomationValue::Text(text)) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default())
}

async fn hidden(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    anyhow::ensure!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("tip")
            .is_none_or(|node| !node.visible),
        "Tooltip remained visible"
    );
    Ok(())
}

fn pack(bounds: AutomationBounds) -> [f32; 4] {
    [bounds.x, bounds.y, bounds.width, bounds.height]
}

fn near(
    name: &str,
    actual: AutomationBounds,
    expected: &Value,
    tolerance: f64,
) -> anyhow::Result<()> {
    for (field, actual) in ["x", "y", "width", "height"].into_iter().zip(pack(actual)) {
        let expected = expected[field].as_f64().unwrap();
        anyhow::ensure!(
            (f64::from(actual) - expected).abs() <= tolerance,
            "{name} {field} {actual} differs from browser {expected}",
        );
    }
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}

fn main() -> anyhow::Result<()> {
    let case = Case::current();
    let mut window = Window::new(WindowConfig {
        title: format!("shadcn/ui - Chart ({})", case.kind),
        width: case.width,
        height: 460,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-chart").step("Native Chart acceptance", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
