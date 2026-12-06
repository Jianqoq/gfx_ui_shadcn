//! Physical label clicks in the same component assemblies as the Chromium reference.
#[path = "../tests/support/label_pressables.rs"]
mod fixture;

use fixture::Fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        input::{Key, MouseButton, NamedKey},
        macros::app,
        semantics::{AutomationSnapshot, AutomationValue},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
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
    (style, mode, theme)
}

fn count(snapshot: &AutomationSnapshot, id: &str) -> anyhow::Result<u64> {
    let Some(AutomationValue::Text(raw)) = &snapshot
        .unique_node_by_automation_id("counts")
        .unwrap()
        .value
    else {
        anyhow::bail!("Missing activation counters");
    };
    let counts: Value = serde_json::from_str(raw)?;
    Ok(counts[id].as_u64().unwrap_or(0))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let reference = std::fs::read("tests/fixtures/label-pressables-browser.json")?;
    let oracle: Value = serde_json::from_slice(&reference)?;
    let profile = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing Chromium profile"))?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-label-pressables-{style}-{mode}.png"
    ))?;
    let mut phases = Vec::new();
    let mut differences = Vec::new();
    for phase in profile["phases"].as_array().unwrap() {
        let id = phase["id"].as_str().unwrap();
        let before = ui.semantics_snapshot().await?;
        let control_id = before.unique_node_by_automation_id(id).unwrap().id;
        let label_id = format!("label-{id}");
        let label = before.unique_node_by_automation_id(&label_id).unwrap();
        let target = if phase["direct"] == true {
            id.to_owned()
        } else {
            format!("caption-{id}")
        };
        let bounds = ui.find_by_id(target).await?.snapshot().await?.bounds;
        ui.click(bounds.center().unwrap(), MouseButton::Left)
            .await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let after = ui.semantics_snapshot().await?;
        let control = after.unique_node_by_automation_id(id).unwrap();
        anyhow::ensure!(control.id == control_id, "{id} was replaced");
        let focus = if control.focused {
            "control"
        } else if after.nodes.iter().any(|node| {
            node.focused
                && matches!(
                    node.automation_id.as_deref(),
                    Some("select-popup" | "select-option")
                )
        }) {
            "popup"
        } else {
            "none"
        };
        let value = match phase["state"].as_str().unwrap() {
            "pressed" => control.pressed,
            "expanded" => control.expanded,
            "selected" => control.selected,
            _ => anyhow::bail!("Unknown observed state"),
        };
        let result = json!({
            "id": id, "direct": phase["direct"], "state": phase["state"],
            "clicks": count(&after, id)? - count(&before, id)?,
            "focus": focus, "value": value,
            "labelled_by_caption": control.labelled_by.contains(&label.id),
        });
        let expected = json!({
            "id": id, "direct": phase["direct"], "state": phase["state"],
            "clicks": phase["clicks"], "focus": phase["focus"], "value": phase["value"],
            "labelled_by_caption": phase["native"] == true && id != "toggle-authored",
        });
        if result != expected {
            differences.push(json!({"actual":result,"expected":expected}));
        }
        phases.push(result);
        if id == "select" {
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
            ui.wait_until_idle(Duration::from_secs(4)).await?;
        }
    }
    std::fs::write(
        format!("artifacts/native-label-pressables-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"phases":phases,
            "reference_sha256":format!("{:x}",Sha256::digest(&reference)),
        }))?,
    )?;
    anyhow::ensure!(differences.is_empty(), "{differences:#?}");
    Ok(())
}

#[app(hierarchy:window,args:Theme)]
struct Demo {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let (_, _, theme) = appearance();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Label and native buttons".into(),
        width: 540,
        height: 520,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-label-pressables")
                .step("Label and direct pointer transactions", capture),
        );
    }
    AppRunner::new(Demo { window }).run(theme)
}
