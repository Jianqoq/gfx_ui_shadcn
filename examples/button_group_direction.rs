//! Validate live-window ButtonGroup direction, source order and geometry.
#[path = "support/button_group_direction_fixture.rs"]
mod fixture;

use fixture::Scene;
use gfx_ui_shadcn::{
    button_group::Orientation,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, NamedKey},
        macros::app,
    },
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let [style, mode, orientation] = profile();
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
        self.direction.set(LayoutDirection::Rtl);
        self.configure(
            ctx,
            &theme,
            if orientation == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            },
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}

fn profile() -> [String; 3] {
    [
        ("SHADCN_STYLE", "nova"),
        ("SHADCN_MODE", "light"),
        ("SHADCN_ORIENTATION", "horizontal"),
    ]
    .map(|(key, default)| std::env::var(key).unwrap_or_else(|_| default.to_owned()))
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let [style, mode, orientation] = profile();
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-group-direction-browser.json"
    ))?;
    let profile = oracle["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["style"] == style && p["mode"] == mode && p["orientation"] == orientation)
        .ok_or_else(|| anyhow::anyhow!("Missing reference for {style}/{mode}/{orientation}"))?;
    let phase = profile["states"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["direction"] == "rtl")
        .unwrap();
    ui.wait_for_id("local-Last").visible().await?;
    for group in phase["groups"].as_array().unwrap() {
        let name = group["name"].as_str().unwrap();
        let origin = ui.find_by_id(name).await?.snapshot().await?.bounds;
        for member in group["members"].as_array().unwrap() {
            let id = format!("{name}-{}", member["name"].as_str().unwrap());
            let bounds = ui.find_by_id(&id).await?.snapshot().await?.bounds;
            let actual = [
                bounds.x - origin.x,
                bounds.y - origin.y,
                bounds.width,
                bounds.height,
            ];
            let expected: [f32; 4] = serde_json::from_value(member["bounds"].clone())?;
            anyhow::ensure!(
                actual
                    .into_iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() <= 0.04),
                "{style}/{mode}/{orientation} {id}: {actual:?}, expected {expected:?}"
            );
        }
    }
    std::fs::create_dir_all("artifacts")?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-button-group-direction-{style}-{mode}-{orientation}.png"
    ))?;
    for id in [
        "inherited-First",
        "inherited-Second",
        "inherited-Last",
        "local-First",
        "local-Second",
        "local-Last",
    ] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(id).focused(true).await?;
    }
    println!("{style}/{mode}/{orientation}: six live boxes and authored Tab order match");
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroup direction".into(),
        width: 480,
        height: 320,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-direction").step(
            "Compare actual RTL and local LTR layouts and Tab order",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
