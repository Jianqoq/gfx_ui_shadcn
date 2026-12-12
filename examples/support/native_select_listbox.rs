//! Replay Chrome's multiple-select chords through the actual native window, including key release.
use super::*;

pub fn scene() -> anyhow::Result<Option<Value>> {
    let Ok(name) = std::env::var("SHADCN_NATIVE_LISTBOX") else {
        return Ok(None);
    };
    let oracle: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/native-select-listbox-browser.json"
    ))?;
    for (key, source) in [
        (
            "source_sha256",
            include_str!("../../upstream/base/native-select.tsx"),
        ),
        (
            "host_sha256",
            include_str!("../../reference/native-selects.tsx"),
        ),
        (
            "case_sha256",
            include_str!("../../tests/fixtures/native-select-cases.json"),
        ),
        (
            "capture_sha256",
            include_str!("../../reference/capture-native-select-listbox.mjs"),
        ),
    ] {
        anyhow::ensure!(
            oracle[key] == format!("{:x}", Sha256::digest(source.as_bytes())),
            "Stale listbox evidence: {key}"
        );
    }
    let scene = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Unknown listbox trace {name}"))?;
    Ok(Some(scene.clone()))
}

pub async fn capture(ui: &UiAutomation, scene: &Value) -> anyhow::Result<()> {
    let name = scene["name"].as_str().unwrap();
    ui.wait_for_id("select").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let mut count = 0;
    for (i, phase) in scene["phases"].as_array().unwrap().iter().enumerate() {
        let op = phase["op"].as_str().unwrap();
        let (key, modifiers) = parse_key(op);
        ui.set_modifiers(modifiers).await?;
        ui.press_key(key).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let mut actual = read(ui).await?;
        let events = actual["events"].as_array().unwrap();
        let delta = events
            .get(count..)
            .ok_or_else(|| anyhow::anyhow!("Lost events after {op}"))?;
        count = events.len();
        actual["events"] = json!(delta);
        for (field, expected) in phase["state"].as_object().unwrap() {
            anyhow::ensure!(
                actual[field] == *expected,
                "listbox {name}/{i}/{op}/{field}: actual {}, browser {expected}",
                actual[field]
            );
        }
    }
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-listbox-{name}.png"))?;
    Ok(())
}
