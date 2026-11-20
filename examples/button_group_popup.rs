//! Real-window tests for popup triggers authored directly inside ButtonGroup.
#[path = "support/button_group_popup_fixture.rs"]
mod fixture;

use fixture::Scene;
use gfx_ui_shadcn::{
    button_group::{ButtonGroupState, Orientation},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        input::{Key, NamedKey},
        macros::app,
        motion::MotionPolicy,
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
        theme.motion.set(MotionPolicy::Instant);
        let state = ButtonGroupState {
            orientation: StateCell::new(if orientation == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            }),
        };
        let details = self.configure(ctx, &theme, &state)?;
        for (command, index) in [("popup.move-first", 0), ("popup.restore-order", 1)] {
            let group = self.popover_group.handle();
            self.register_command(
                ctx,
                &gfx_ui::Command::new(command, "Move the existing popover trigger", move |_| {
                    group.move_child(details, index)?;
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}

async fn check_anchor(
    ui: &UiAutomation,
    trigger: &str,
    popup: &str,
    reference: &Value,
) -> anyhow::Result<()> {
    ui.wait_for_id(popup).visible().await?;
    let a = ui.find_by_id(trigger).await?.snapshot().await?.bounds;
    let p = ui.find_by_id(popup).await?.snapshot().await?.bounds;
    let actual = [p.x - a.x, p.y - (a.y + a.height)];
    let expected: [f32; 2] = serde_json::from_value(reference.clone())?;
    // Browser placement rounds to device pixels while the group layout keeps fractional widths.
    anyhow::ensure!(
        actual
            .into_iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= 0.52),
        "{trigger}: {actual:?}, expected {expected:?}"
    );
    Ok(())
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let [style, mode, orientation] = profile();
    let variant = format!("{style}-{mode}-{orientation}");
    let source: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-group-popup-browser.json"
    ))?;
    let fixture = source["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["style"] == style && p["mode"] == mode && p["orientation"] == orientation)
        .ok_or_else(|| anyhow::anyhow!("Missing source profile {variant}"))?;
    ui.wait_for_id("disabled-End").visible().await?;
    for group in fixture["groups"].as_array().unwrap() {
        let name = group["name"].as_str().unwrap();
        let origin = ui.find_by_id(name).await?.snapshot().await?.bounds;
        for member in group["members"].as_array().unwrap() {
            let id = format!("{name}-{}", member["name"].as_str().unwrap());
            let bound = ui.find_by_id(&id).await?.snapshot().await?.bounds;
            let actual = [
                bound.x - origin.x,
                bound.y - origin.y,
                bound.width,
                bound.height,
            ];
            let expected: [f32; 4] = serde_json::from_value(member["bounds"].clone())?;
            anyhow::ensure!(
                actual
                    .into_iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() <= 0.05),
                "{variant} {id}: {actual:?}, expected {expected:?}"
            );
        }
    }
    std::fs::create_dir_all("artifacts")?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-button-group-popup-{variant}.png"))?;

    for id in ["popover-Prev", "popover-Details"] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(id).focused(true).await?;
    }
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-button-group-popup-{variant}-focus.png"
    ))?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("popover-Details").expanded(true).await?;
    check_anchor(
        ui,
        "popover-Details",
        "details-popup",
        &fixture["detailsAnchor"],
    )
    .await?;
    let panel = ui.find_by_id("details-popup").await?.snapshot().await?;
    ui.invoke_command("popup.move-first").await?;
    ui.wait_until_idle(std::time::Duration::from_secs(3))
        .await?;
    check_anchor(
        ui,
        "popover-Details",
        "details-popup",
        &fixture["detailsAnchor"],
    )
    .await?;
    let moved = ui.find_by_id("details-popup").await?.snapshot().await?;
    anyhow::ensure!(moved.id == panel.id, "Reordering replaced the open panel");
    let distance =
        (moved.bounds.x - panel.bounds.x).abs() + (moved.bounds.y - panel.bounds.y).abs();
    anyhow::ensure!(
        distance > 30.,
        "Panel did not follow the moved trigger: {:?} -> {:?}",
        panel.bounds,
        moved.bounds
    );
    ui.invoke_command("popup.restore-order").await?;
    ui.wait_until_idle(std::time::Duration::from_secs(3))
        .await?;
    check_anchor(
        ui,
        "popover-Details",
        "details-popup",
        &fixture["detailsAnchor"],
    )
    .await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id("popover-Details")
        .expanded(false)
        .focused(true)
        .await?;
    for id in ["popover-Next", "menu-Follow", "menu-Menu"] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(id).focused(true).await?;
    }
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("open-menu-Profile").focused(true).await?;
    check_anchor(ui, "menu-Menu", "open-menu", &fixture["menuAnchor"]).await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("open-menu-Settings").focused(true).await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-button-group-popup-{variant}-open.png"
    ))?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("result").value("Settings").await?;
    ui.wait_for_id("menu-Menu").focused(true).await?;
    for id in ["bare-Prev", "bare-Bare"] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(id).focused(true).await?;
    }
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("bare-popup").visible().await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id("bare-Bare")
        .expanded(false)
        .focused(true)
        .await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("disabled-End").focused(true).await?;
    println!(
        "{variant}: nine button boxes, two anchored panels, activation and focus return match"
    );
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroup popup triggers".into(),
        width: 520,
        height: 480,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-popup").step(
            "Compare original buttons and navigate anchored popups",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
