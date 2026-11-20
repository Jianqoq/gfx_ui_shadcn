//! Real-window parity for live ButtonGroup slotted membership.
#[path = "support/button_group_slots_fixture.rs"]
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
    .map(|(name, fallback)| std::env::var(name).unwrap_or_else(|_| fallback.to_owned()))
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
            &fixture::SlotState::default(),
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
        "../tests/fixtures/button-group-slots-browser.json"
    ))?;
    let profile = source["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["style"] == style && p["mode"] == mode && p["orientation"] == orientation)
        .unwrap();
    ui.wait_for_id("before").visible().await?;
    let before = ui.find_by_id("before").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("before").focused(true).await?;
    let first = before.snapshot().await?.id;
    let origin = ui
        .find_by_id(fixture::GROUP)
        .await?
        .snapshot()
        .await?
        .bounds;
    std::fs::create_dir_all("artifacts")?;
    for (i, phase) in profile["phases"].as_array().unwrap().iter().enumerate() {
        if i != 0 {
            ui.invoke_command(fixture::NEXT).await?;
        }
        let index = phase["index"].as_u64().unwrap();
        for part in phase["parts"].as_array().unwrap() {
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
                "{variant} slot phase {index} {id}: {actual:?} != {expected:?}"
            );
        }
        anyhow::ensure!(before.snapshot().await?.id == first);
        ui.wait_for_id("before").focused(true).await?;
        if index == 1 || index == 3 {
            ui.wait_until_idle(std::time::Duration::from_secs(2))
                .await?;
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-button-group-slots-{variant}-{index}.png"
            ))?;
        }
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("after").focused(true).await?;
    println!("{variant}: live slot geometry, stable focus and usual Tab order");
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroup live slots".into(),
        width: 420,
        height: 260,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-slots").step(
            "Update slot declarations on retained children",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
