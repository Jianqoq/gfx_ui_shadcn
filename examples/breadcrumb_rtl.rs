//! Real native acceptance for wrapped Breadcrumb rows, icon direction, and focus order.
#[path = "support/breadcrumb_rtl_fixture.rs"]
pub mod scene;

use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        input::{Key, NamedKey},
        macros::app,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
use serde_json::Value;
use std::time::Duration;

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<scene::Scene>,
}

fn profile() -> anyhow::Result<(String, String, u32, &'static str)> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let viewport = std::env::var("SHADCN_WIDTH")
        .unwrap_or_else(|_| "640".into())
        .parse()?;
    let phase = if std::env::var("SHADCN_DIRECTION").as_deref() == Ok("rtl") {
        "css-rtl"
    } else {
        "initial"
    };
    Ok((style, mode, viewport, phase))
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let (style, mode, viewport, phase) = profile()?;
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/breadcrumb-rtl-browser.json"
    ))?;
    let expected = fixture["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["style"] == style && row["mode"] == mode && row["viewport"] == viewport)
        .ok_or_else(|| anyhow::anyhow!("missing browser profile {style}/{mode}/{viewport}"))?;
    let traces = expected["phases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["phase"] == phase)
        .unwrap();
    ui.wait_for_id("inherited first").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    for trace in traces["trails"].as_array().unwrap() {
        let name = trace["name"].as_str().unwrap();
        let origin = ui.find_by_id(name).await?.snapshot().await?.bounds;
        let crop = |key: &str| -> anyhow::Result<(u32, u32, u32, u32)> {
            let [x, y, w, h]: [f32; 4] = serde_json::from_value(trace["boxes"][key].clone())?;
            Ok((
                (origin.x + x).round() as u32,
                (origin.y + y).round() as u32,
                w.round() as u32,
                h.round() as u32,
            ))
        };
        for label in ["first", "second"] {
            let id = format!("{name} {label}");
            let [x, y, w, h]: [f32; 4] = serde_json::from_value(trace["boxes"][label].clone())?;
            let b = ui.find_by_id(&id).await?.snapshot().await?.bounds;
            assert_eq!(
                [b.x - origin.x, b.y - origin.y, b.width, b.height],
                [x, y, w, h]
            );
        }

        let arrow = ui.screenshot_logical(crop("default")?).await?;
        let width = arrow.width() as usize;
        let height = arrow.height() as usize;
        let rgba = arrow.rgba8();
        // The stroke tip crosses the two center rows. Its side uniquely identifies the
        // authored chevron orientation and remains robust at fractional display scales.
        let mut weights = [0_u32; 2];
        for y in (height / 2).saturating_sub(1)..height.div_ceil(2) + 1 {
            for x in 0..width {
                let pixel = (y * width + x) * 4;
                weights[usize::from(x >= width / 2)] += u32::from(rgba[pixel].abs_diff(rgba[0]));
            }
        }
        let expected_left = trace["chevron"] == "180deg";
        anyhow::ensure!(
            if expected_left {
                weights[0] > weights[1]
            } else {
                weights[1] > weights[0]
            },
            "{name} {phase} chevron ink {weights:?} disagrees with the browser"
        );

        let custom = ui.screenshot_logical(crop("custom")?).await?;
        let mut sides = [0_u32; 2];
        for (index, pixel) in custom.rgba8().as_chunks::<4>().0.iter().enumerate() {
            if *pixel == [21, 123, 83, 255] {
                sides[usize::from(
                    index % custom.width() as usize >= custom.width() as usize / 2,
                )] += 1;
            }
        }
        anyhow::ensure!(
            sides[0] > 0 && sides[1] == 0,
            "{name} custom glyph changed orientation"
        );
    }
    std::fs::create_dir_all("artifacts")?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-breadcrumb-rtl-{style}-{mode}-{viewport}-{phase}.png"
    ))?;
    ui.find_by_id("inherited first").await?.focus().await?;
    for id in ["inherited second", "nested-ltr first", "nested-ltr second"] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(id).focused(true).await?;
    }
    println!(
        "{style} {mode} {viewport} {phase}: chevrons, custom glyphs, link boxes and native Tab matched"
    );
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let (_, _, width, _) = profile()?;
    let window = Window::new(WindowConfig {
        title: "Native Breadcrumb direction".into(),
        width,
        height: 160,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("breadcrumb-rtl").step(
            "Verify actual chevrons, authored glyphs and source focus order",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
