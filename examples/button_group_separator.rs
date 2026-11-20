//! Real native comparison of the default and authored ButtonGroup dividers.
#[path = "support/button_group_separator_fixture.rs"]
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
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;

fn profile() -> [String; 3] {
    [
        ("SHADCN_STYLE", "nova"),
        ("SHADCN_MODE", "light"),
        ("SHADCN_ORIENTATION", "horizontal"),
    ]
    .map(|(var, fallback)| std::env::var(var).unwrap_or_else(|_| fallback.to_owned()))
}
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
        self.configure(
            ctx,
            &theme,
            if orientation == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            },
            &fixture::DividerState::default(),
        )
    }
}
#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let [style, mode, orientation] = profile();
    let variant = format!("{style}-{mode}-{orientation}");
    let source: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-group-separator-browser.json"
    ))?;
    let profile = source["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["style"] == style && p["mode"] == mode && p["orientation"] == orientation)
        .unwrap();
    ui.wait_for_id(fixture::AUTHORED).visible().await?;
    let original = ui.find_by_id(fixture::AUTHORED).await?.snapshot().await?.id;
    let origin = ui
        .find_by_id(fixture::GROUP)
        .await?
        .snapshot()
        .await?
        .bounds;
    std::fs::create_dir_all("artifacts")?;
    for state in profile["states"].as_array().unwrap() {
        let phase = state["phase"].as_u64().unwrap();
        for part in state["parts"].as_array().unwrap() {
            let id = part["id"].as_str().unwrap();
            let node = ui.find_by_id(id).await?.snapshot().await?;
            let bounds = node.bounds;
            let actual = [
                bounds.x - origin.x,
                bounds.y - origin.y,
                bounds.width,
                bounds.height,
            ];
            let expected: [f32; 4] = serde_json::from_value(part["bounds"].clone())?;
            anyhow::ensure!(
                actual == expected,
                "{variant} phase {phase} {id}: native {actual:?}, browser {expected:?}"
            );
            if id == fixture::AUTHORED {
                anyhow::ensure!(
                    node.id == original && node.name.as_deref() == Some("Custom divider")
                );
            }
        }
        if phase <= 1 {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-button-group-separator-{variant}-{phase}.png"
            ))?;
        }
        if phase < 3 {
            ui.invoke_command("divider.next").await?;
        }
    }
    ui.find_by_id("before").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id(fixture::AUTHORED).focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("after").focused(true).await?;
    println!("{variant}: divider geometry and authored keyboard traversal match");
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroup divider".into(),
        width: 480,
        height: 290,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-separator")
            .step("Change the retained divider orientation", |ui| async move {
                check(&ui).await
            }),
    );
    AppRunner::new(Example { window }).run(())
}
