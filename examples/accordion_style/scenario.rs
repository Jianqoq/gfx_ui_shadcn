use gfx_ui_shadcn::gfx_ui::{
    automation::{AutomationScenario, UiAutomation},
    input::{Key, NamedKey},
};
use std::time::Duration;
async fn capture(
    ui: &UiAutomation,
    prefix: &str,
    phase: &str,
) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/{prefix}-{phase}.png"))?;
    Ok(serde_json::json!({"phase":phase,"boxes":super::capture::metrics(&snapshot)}))
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::fixture::profile();
    let style = if style == gfx_ui_shadcn::style::Style::Vega {
        "vega"
    } else {
        "nova"
    };
    let mode = if mode == gfx_ui_shadcn::theme::Mode::Dark {
        "dark"
    } else {
        "light"
    };
    let prefix = format!("native-accordion-style-{style}-{mode}");
    std::fs::create_dir_all("artifacts")?;
    ui.wait_for_id("editor").value("Fresh value").await?;
    ui.move_mouse((750., 570.)).await?;
    let mut states = vec![capture(&ui, &prefix, "initial").await?];
    let original_inner = ui.find_by_id("inner").await?.snapshot().await?.id;
    let original_editor = ui.find_by_id("editor").await?.snapshot().await?.id;
    ui.find_by_id("padding").await?.click().await?;
    ui.move_mouse((750., 570.)).await?;
    states.push(capture(&ui, &prefix, "roomy").await?);
    ui.find_by_id("skin").await?.click().await?;
    ui.move_mouse((750., 570.)).await?;
    states.push(capture(&ui, &prefix, "alternate-style").await?);
    assert_eq!(
        ui.find_by_id("inner").await?.snapshot().await?.id,
        original_inner
    );
    assert_eq!(
        ui.find_by_id("editor").await?.snapshot().await?.id,
        original_editor
    );
    ui.find_by_id("editor")
        .await?
        .set_value("Changed value")
        .await?;
    ui.find_by_id("trigger").await?.click().await?;
    states.push(capture(&ui, &prefix, "closed").await?);
    assert!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("editor")
            .is_none()
    );
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.wait_for_id("editor").value("Fresh value").await?;
    ui.move_mouse((750., 570.)).await?;
    states.push(capture(&ui, &prefix, "reopened").await?);
    let fresh_inner = ui.find_by_id("inner").await?.snapshot().await?.id;
    let fresh_editor = ui.find_by_id("editor").await?.snapshot().await?.id;
    assert_ne!(fresh_inner, original_inner);
    assert_ne!(fresh_editor, original_editor);
    ui.find_by_id("keep").await?.click().await?;
    ui.find_by_id("editor")
        .await?
        .set_value("Retained value")
        .await?;
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.find_by_id("padding").await?.click().await?;
    ui.move_mouse((750., 570.)).await?;
    states.push(capture(&ui, &prefix, "kept-closed").await?);
    assert!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("inner")
            .is_none()
    );
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("editor").value("Retained value").await?;
    ui.move_mouse((750., 570.)).await?;
    states.push(capture(&ui, &prefix, "retained").await?);
    assert_eq!(
        ui.find_by_id("inner").await?.snapshot().await?.id,
        fresh_inner
    );
    assert_eq!(
        ui.find_by_id("editor").await?.snapshot().await?.id,
        fresh_editor
    );
    let evidence = serde_json::json!({"states":states,"steps":["padding:retain-owners","trigger-style:retain-owners","default:reopen-fresh","keep:retain-live-styles"]});
    std::fs::write(
        format!("artifacts/{prefix}.json"),
        serde_json::to_string_pretty(&evidence)?,
    )?;
    Ok(())
}
pub fn acceptance() -> AutomationScenario {
    AutomationScenario::new("native-accordion-style").step(
        "independent native parts, live inner styles and retained identity",
        run,
    )
}

pub fn focus_reentry() -> AutomationScenario {
    AutomationScenario::new("keyboard-focus-reentry").step(
        "modality callbacks cannot retarget the originating raw key or activation",
        |ui| async move {
            ui.wait_for_id("editor").value("Fresh value").await?;
            ui.find_by_id("trigger").await?.click().await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            ui.press_key(Key::Named(NamedKey::Space)).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let snapshot = ui.semantics_snapshot().await?;
            assert!(
                snapshot.unique_node_by_automation_id("editor").is_none(),
                "the starting Space activated the displaced or disabled Trigger"
            );
            let (style, _) = super::fixture::profile();
            let style = if style == gfx_ui_shadcn::style::Style::Nova {
                "Nova"
            } else {
                "Vega"
            };
            ui.wait_for_id("status")
                .value(format!("Compact · {style} · Keep off · Raw 0"))
                .await?;
            if std::env::var("SHADCN_FOCUS_EDGE").as_deref() == Ok("redirect") {
                ui.wait_for_id("skin").focused(true).await?;
            } else {
                assert!(snapshot.nodes.iter().all(|n| !n.focused));
            }
            Ok(())
        },
    )
}
