//! Real-window parity for the HTML size attribute of the official Input and InputGroupInput.
#[path = "support/input_columns_fixture.rs"]
mod fixture;

use fixture::Scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, ModifiersState, NamedKey},
        macros::app,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;

fn profile() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = profile();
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
        self.configure(ctx, &theme, &fixture::values())
    }
}
#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}
async fn check_widths(ui: &UiAutomation, expected: &Value) -> anyhow::Result<()> {
    for (id, width) in fixture::EDITORS
        .into_iter()
        .zip(expected.as_array().unwrap())
    {
        let actual = ui.find_by_id(id).await?.snapshot().await?.bounds.width;
        let width = width.as_f64().unwrap() as f32;
        anyhow::ensure!(
            actual == width,
            "{id} is {actual}, browser measures {width}"
        );
    }
    Ok(())
}
async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = profile();
    let source: Value =
        serde_json::from_str(include_str!("../tests/fixtures/input-columns-browser.json"))?;
    for width in [520, 920] {
        ui.resize_logical(width, 340).await?;
        let expected = source["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| {
                entry["style"] == style && entry["mode"] == mode && entry["width"] == width
            })
            .unwrap();
        let small = &expected["changes"][1]["widths"];
        let normal = &expected["defaultWidths"];
        check_widths(ui, normal).await?;
        let input = ui.find_by_id("grouped").await?;
        input.focus().await?;
        ui.set_modifiers(ModifiersState::CONTROL).await?;
        ui.press_key(Key::Character("a".into())).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.invoke_command("input.toggle-columns").await?;
        ui.wait_for_id("grouped").focused(true).await?;
        check_widths(ui, small).await?;
        // Replacement proves the original selection survives the live layout change.
        ui.type_text(fixture::LONG_VALUE).await?;
        ui.wait_for_id("grouped").value(fixture::LONG_VALUE).await?;
        check_widths(ui, small).await?;
        std::fs::create_dir_all("artifacts")?;
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-input-columns-{style}-{mode}-{width}.png"
        ))?;
        ui.invoke_command("input.toggle-columns").await?;
        check_widths(ui, normal).await?;
        ui.press_key(Key::Named(NamedKey::Home)).await?;
    }
    println!(
        "{style}/{mode}: column changes, editing focus and explicit widths match at 520 and 920px"
    );
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native input columns".into(),
        width: 520,
        height: 340,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("input-columns").step(
            "Change columns while the original editor stays focused",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
