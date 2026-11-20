//! Actual-window Attachment Spinner measurements used by the installed browser comparison.
use super::fixture::MediaComposition;
use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, semantics::SemanticRole};
use serde_json::json;
use std::{path::Path, time::Duration};

pub async fn run(ui: UiAutomation, composition: MediaComposition) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    let folder = Path::new("artifacts/attachment-media-spinner");
    std::fs::create_dir_all(folder)?;
    let prefix = format!("{style}-{mode}-{composition:?}").to_lowercase();
    ui.wait_for_id("h-default-spinner").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let mut rows = Vec::new();
    for name in ["h-default", "h-sm", "h-xs", "v-default", "v-sm", "v-xs"] {
        let id = format!("{name}-spinner");
        let spinner = snapshot
            .unique_node_by_automation_id(&id)
            .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?;
        anyhow::ensure!(
            spinner.role == SemanticRole::Status,
            "{id} lost status semantics"
        );
        anyhow::ensure!(
            spinner.name.as_deref() == Some("Loading"),
            "{id} lost its accessible name"
        );
        rows.push(json!({"case":name,"size":[spinner.bounds.width, spinner.bounds.height]}));
    }
    ui.screenshot_full()
        .await?
        .save(folder.join(format!("{prefix}.png")))?;
    std::fs::write(
        folder.join(format!("{prefix}.json")),
        serde_json::to_string_pretty(&rows)?,
    )?;
    println!(
        "{prefix}: {} Spinner bounds and status nodes recorded",
        rows.len()
    );
    Ok(())
}
