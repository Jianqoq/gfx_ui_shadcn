//! Real-window acceptance for InputGroup as a direct ButtonGroup member.
#[path = "support/button_group_input_group_fixture.rs"]
mod fixture;

use fixture::Scene;
use gfx_ui_shadcn::{
    button_group::{ButtonGroupState, Orientation},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, ModifiersState, NamedKey},
        macros::app,
        var::StateCell,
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
    .map(|(name, default)| std::env::var(name).unwrap_or_else(|_| default.to_owned()))
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _: &mut BuildContext, _: ()) -> anyhow::Result<()> {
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
        let state = ButtonGroupState {
            orientation: StateCell::new(if orientation == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            }),
        };
        self.configure(&theme, &state)?;
        Ok(())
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
        "../tests/fixtures/button-group-input-group-browser.json"
    ))?;
    let profile = source["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["style"] == style && p["mode"] == mode && p["orientation"] == orientation)
        .ok_or_else(|| anyhow::anyhow!("Missing source profile {variant}"))?;
    ui.wait_for_id("middle-input").visible().await?;
    compare(ui, &variant, orientation.as_str(), 520., &profile["groups"]).await?;
    for viewport in profile["responsive"].as_array().unwrap() {
        let width = viewport["width"].as_u64().unwrap() as u32;
        ui.resize_logical(width, 640).await?;
        compare(
            ui,
            &variant,
            orientation.as_str(),
            width as f32,
            &viewport["groups"],
        )
        .await?;
    }
    ui.resize_logical(520, 640).await?;
    compare(ui, &variant, orientation.as_str(), 520., &profile["groups"]).await?;

    std::fs::create_dir_all("artifacts")?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-button-group-input-group-{variant}.png"
    ))?;

    ui.find_by_id("middle-Prev").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("middle-input")
        .focused(true)
        .value("Cash")
        .await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-button-group-input-group-{variant}-focus.png"
    ))?;

    ui.press_key(Key::Named(NamedKey::End)).await?;
    ui.type_text(" account").await?;
    ui.wait_for_id("middle-input").value("Cash account").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("middle-Next").focused(true).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    ui.wait_for_id("middle-input").focused(true).await?;
    ui.type_text("Wire").await?;
    ui.wait_for_id("middle-input").value("Wire").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("middle-Next").focused(true).await?;
    ui.find_by_id("middle-addon").await?.click().await?;
    ui.wait_for_id("middle-input").focused(true).await?;
    ui.type_text(" USD").await?;
    ui.wait_for_id("middle-input").value("Wire USD").await?;
    let single = ui.find_by_id("single-input").await?;
    let initial = single.snapshot().await?.bounds;
    single.click().await?;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    let suffix = " held in this account, with a long value that would otherwise expand the input";
    ui.type_text(suffix).await?;
    ui.wait_for_id("single-input")
        .value(format!("Cash{suffix}"))
        .await?;
    let edited = single.snapshot().await?.bounds;
    anyhow::ensure!(
        initial == edited,
        "{variant}: editing resized the intrinsic input"
    );
    println!(
        "{variant}: fixed and natural widths, native editing, Tab order and addon focus match"
    );
    Ok(())
}
async fn compare(
    ui: &UiAutomation,
    variant: &str,
    orientation: &str,
    viewport: f32,
    groups: &Value,
) -> anyhow::Result<()> {
    let orientation = if orientation == "vertical" {
        Orientation::Vertical
    } else {
        Orientation::Horizontal
    };
    for group in groups.as_array().unwrap() {
        let name = group["name"].as_str().unwrap();
        if fixture::has_narrow_fit_content_difference(viewport, orientation, name) {
            continue;
        }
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
                    .all(|(a, b)| (a - b).abs() <= 0.07),
                "{variant} {viewport}px {id}: {actual:?}, expected {expected:?}"
            );
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroup InputGroup composition".into(),
        width: 520,
        height: 640,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-input-group").step(
            "Compare the joined surface and edit the original control",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
