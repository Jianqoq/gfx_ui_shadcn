//! Read native geometry and activation after real interaction; source comparison is separate.
use anyhow::Context;
use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub fn scenario() -> AutomationScenario {
    AutomationScenario::new("native-items").step("official Item composition", run)
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = std::env::var("SHADCN_ITEM").unwrap_or_else(|_| "default-default".into());
    let cases: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/items-browser.json"))?;
    let spec = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["style"] == style && s["mode"] == mode && s["name"] == name)
        .context("missing source Item case")?;
    ui.wait_for_id("group").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    let mut phases = Vec::new();
    for phase in spec["phases"].as_array().unwrap() {
        let op = phase["op"].as_str().unwrap();
        match op {
            "initial" => {}
            "action" => ui.find_by_id("action").await?.click().await?,
            "size" | "description" | "media" => ui.invoke_command(format!("items.{op}")).await?,
            "hover" => {
                let b = ui.find_by_id("item").await?.snapshot().await?.bounds;
                ui.move_mouse((b.x + b.width * 0.5, b.y + b.height * 0.5))
                    .await?;
            }
            "tab" => ui.press_key(Key::Named(NamedKey::Tab)).await?,
            "space" => ui.press_key(Key::Named(NamedKey::Space)).await?,
            "enter" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            _ => anyhow::bail!("unknown Item operation"),
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let counter = snapshot
            .unique_node_by_automation_id("item-state")
            .context("missing Item state")?;
        let Some(AutomationValue::Text(count)) = &counter.value else {
            anyhow::bail!("missing activation count")
        };
        assert_eq!(
            count.parse::<u64>()?,
            phase["state"]["count"].as_u64().unwrap(),
            "{style} {mode} {name} {op}"
        );
        let mut rows = Vec::new();
        for row in phase["state"]["rows"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            if row["box"]["width"] == 0 && row["box"]["height"] == 0 {
                continue;
            }
            let node = snapshot
                .unique_node_by_automation_id(id)
                .with_context(|| format!("missing {id} in {name}"))?;
            let b = node.bounds;
            assert_eq!(
                node.focused,
                row["focus"].as_bool().unwrap(),
                "{name} {op} {id} focus"
            );
            rows.push(json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},"role":format!("{:?}",node.role)}));
        }
        let frame = if phase["frame"].is_string() {
            let frame = format!(
                "artifacts/native-items-{style}-{mode}-{name}-phase{}.png",
                phases.len()
            );
            ui.screenshot_full().await?.save(&frame)?;
            Some(frame)
        } else {
            None
        };
        phases.push(json!({"op":op,"rows":rows,"count":count.parse::<u64>()?,"frame":frame}));
    }
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-items-{style}-{mode}-{name}.png"))?;
    let reference_sha256 = format!(
        "{:x}",
        Sha256::digest(include_bytes!("../../tests/fixtures/items-browser.json"))
    );
    std::fs::write(
        format!("artifacts/native-items-{style}-{mode}-{name}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"phases":phases,"all_assertions_completed":true,"reference_sha256":reference_sha256}),
        )?,
    )?;
    Ok(())
}
