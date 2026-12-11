use super::{fixture, frames};
use gfx_ui_shadcn::{
    gfx_ui::{
        build::BuildContext, elements::DynChildren, layout::StyleExt, motion::MotionPolicy,
        prelude::*,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

pub const WIDTH: u32 = 760;
pub const HEIGHT: u32 = 360;

pub struct Case {
    pub name: String,
    pub style: String,
    pub scale: f32,
    side: String,
    x: f32,
    y: f32,
    width: f32,
    calculated_offsets: bool,
    geometry: Value,
}

pub fn cases() -> Vec<Case> {
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-anchor-geometry-browser.json"
    ))
    .expect("valid Select geometry captured from the pinned browser");
    source
        .into_iter()
        .map(|case| Case {
            name: case["name"].as_str().unwrap().to_owned(),
            style: case["style"].as_str().unwrap().to_owned(),
            scale: number(&case, "scale"),
            side: case["side"].as_str().unwrap().to_owned(),
            x: number(&case, "x"),
            y: number(&case, "y"),
            width: number(&case, "width"),
            calculated_offsets: case["offsets"] == "calculated",
            geometry: case["geometry"].clone(),
        })
        .collect()
}

fn number(value: &Value, key: &str) -> f32 {
    value[key].as_f64().unwrap() as f32
}

pub fn measure(root: &mut DynChildren, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
    let size = (WIDTH as f32, HEIGHT as f32);
    root.width(px(size.0)).height(px(size.1));
    let theme = Theme::new(
        Mode::Light,
        if case.style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    theme.motion.set(MotionPolicy::Instant);
    let spec = serde_json::json!({
        "id": "anchor-geometry", "value": "option-0", "longList": true,
        "alignItemWithTrigger": false, "side": case.side,
        "calculatedOffsets": case.calculated_offsets,
    });
    let (x, y, width) = (case.x, case.y, case.width);
    root.handle()
        .push_with::<fixture::Case, _>(move |host, ctx| {
            host.configure(ctx, &theme, &spec, "light")?;
            host.trigger
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(y))
                .width(px(width));
            host.select.context().open()?;
            Ok(())
        })?;
    let snapshot = frames::idle(root, ctx, size)?;
    let popup = snapshot
        .unique_node_by_automation_id("light-anchor-geometry-content")
        .ok_or_else(|| anyhow::anyhow!("{} {}: missing popup", case.style, case.name))?;
    let b = popup.bounds;
    let differences = [
        ("x", b.x),
        ("y", b.y),
        ("width", b.width),
        ("height", b.height),
    ]
    .into_iter()
    .filter_map(|(axis, native)| {
        let browser = number(&case.geometry, axis);
        // Chromium quantizes CSS lengths to 1/64px while the native layout retains fractions.
        ((native - browser).abs() > 0.02)
            .then(|| format!("{axis}: native {native}, Chromium {browser}"))
    })
    .collect::<Vec<_>>();
    anyhow::ensure!(
        differences.is_empty(),
        "{} {}: {}",
        case.style,
        case.name,
        differences.join("; ")
    );
    Ok(())
}
