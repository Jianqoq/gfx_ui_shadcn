//! Paired browser and native layout, keyboard and resize checks.
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, NamedKey},
};
use std::time::Duration;

async fn record_layout(
    ui: &UiAutomation,
    viewport: u32,
    metrics: &mut Vec<serde_json::Value>,
) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    let mut measure = |id: &str| -> anyhow::Result<()> {
        let node = snapshot
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("expected one visible pagination part {id}"))?;
        let b = node.bounds;
        // An authored Button can expose its caption on a child. Keep that
        // evidence separate from an explicit name on the owner.
        let captions: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|child| child.visible && child.parent == Some(node.id))
            .filter_map(|child| child.name.as_deref())
            .collect();
        metrics.push(serde_json::json!({
            "viewport": viewport, "id": id, "role": format!("{:?}", node.role),
            "name": node.name, "captions": captions, "current": node.current_page,
            "x": b.x, "y": b.y, "width": b.width, "height": b.height,
        }));
        Ok(())
    };
    if viewport == 1040 {
        for id in [
            "light-pages-previous",
            "light-pages-1",
            "light-pages-2",
            "light-pages-3",
            "light-pages-next",
            "light-size-xs",
            "light-size-sm",
            "light-size-default",
            "light-size-lg",
            "light-size-icon-xs",
            "light-size-icon-sm",
            "light-size-icon",
            "light-size-icon-lg",
        ] {
            measure(id)?;
        }
    }
    for mode in ["light", "dark"] {
        measure(&format!("{mode}-ranges"))?;
        for page in 1..=3 {
            measure(&format!("{mode}-range-{page}"))?;
        }
    }
    Ok(())
}

async fn check_blank_directional_labels(
    ui: &UiAutomation,
    compact_width: f32,
) -> anyhow::Result<()> {
    for mode in ["light", "dark"] {
        let previous_id = format!("{mode}-custom-previous");
        let next_id = format!("{mode}-custom-next");
        let previous = ui.wait_for_id(previous_id.as_str()).visible().await?;
        let next = ui.wait_for_id(next_id.as_str()).visible().await?;
        let ids = (previous.snapshot().await?.id, next.snapshot().await?.id);
        previous.focus().await?;
        for width in [720, 639, 640, 639] {
            ui.resize_logical(width, 440).await?;
            ui.wait_until_idle(Duration::from_secs(5)).await?;
            let expected = compact_width + if width < 640 { 0.0 } else { 6.0 };
            let left = previous.snapshot().await?;
            let right = next.snapshot().await?;
            assert_eq!((left.id, right.id), ids);
            assert!(left.focused);
            for (node, name) in [(left, "Go to previous page"), (right, "Go to next page")] {
                assert_eq!(node.name.as_deref(), Some(name));
                assert_eq!(
                    node.bounds.width, expected,
                    "{mode} at {width}px for {name}"
                );
            }
        }
    }
    println!("Pagination blank labels preserve layout, names and focus");
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let timeout = Duration::from_secs(5);
    let suffix = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        "-vega"
    } else {
        ""
    };
    if std::env::var_os("SHADCN_PAGINATION_BLANK_LABELS").is_some() {
        let compact_width = if suffix.is_empty() { 34.0 } else { 36.0 };
        return check_blank_directional_labels(&ui, compact_width).await;
    }
    let link = ui.wait_for_id("light-pages-2").visible().await?;
    assert_eq!(link.snapshot().await?.current_page, Some(true));
    let mut metrics = Vec::new();
    record_layout(&ui, 1040, &mut metrics).await?;
    ui.move_mouse((1020.0, 420.0)).await?;
    ui.wait_until_idle(timeout).await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-pagination{suffix}.png"))?;
    link.focus().await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.wait_until_idle(timeout).await?;
    assert_eq!(
        ui.find_by_id("light-status")
            .await?
            .snapshot()
            .await?
            .name
            .as_deref(),
        Some("Page 2 / 0 activations")
    );
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_until_idle(timeout).await?;
    assert_eq!(
        ui.find_by_id("light-status")
            .await?
            .snapshot()
            .await?
            .name
            .as_deref(),
        Some("Page 2 / 1 activations")
    );
    let third = ui.find_by_id("light-pages-3").await?;
    third.click().await?;
    ui.wait_until_idle(timeout).await?;
    assert_eq!(third.snapshot().await?.current_page, Some(true));
    assert_eq!(link.snapshot().await?.current_page, Some(false));
    assert!(third.snapshot().await?.focused);
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    assert!(
        ui.find_by_id("light-pages-next")
            .await?
            .snapshot()
            .await?
            .focused
    );
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    assert!(third.snapshot().await?.focused);
    ui.resize_logical(600, 440).await?;
    ui.move_mouse((590.0, 430.0)).await?;
    ui.wait_until_idle(timeout).await?;
    record_layout(&ui, 600, &mut metrics).await?;
    let previous = ui
        .find_by_id("light-pages-previous")
        .await?
        .snapshot()
        .await?;
    let expected = if suffix.is_empty() { 34.0 } else { 36.0 };
    assert!((previous.bounds.width - expected).abs() < 0.01);
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-pagination-narrow{suffix}.png"))?;
    ui.resize_logical(640, 440).await?;
    ui.wait_until_idle(timeout).await?;
    record_layout(&ui, 640, &mut metrics).await?;
    std::fs::write(
        format!("artifacts/native-pagination{suffix}-metrics.json"),
        serde_json::to_string_pretty(&metrics)?,
    )?;
    assert!(
        ui.find_by_id("light-pages-previous")
            .await?
            .snapshot()
            .await?
            .bounds
            .width
            > 90.0
    );
    let status = ui.find_by_id("light-status").await?;
    let placeholder = ui.find_by_id("light-size-icon").await?;
    placeholder.focus().await?;
    for key in [NamedKey::Space, NamedKey::Enter] {
        ui.press_key(Key::Named(key)).await?;
    }
    ui.wait_until_idle(timeout).await?;
    assert_eq!(
        status.snapshot().await?.name.as_deref(),
        Some("Page 3 / 2 activations")
    );
    placeholder.click().await?;
    ui.wait_until_idle(timeout).await?;
    assert_eq!(
        status.snapshot().await?.name.as_deref(),
        Some("Placeholder clicked")
    );
    let previous = ui.find_by_id("light-custom-previous").await?;
    assert_eq!(
        previous.snapshot().await?.name.as_deref(),
        Some("Go to previous page")
    );
    previous.focus().await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    assert_eq!(
        status.snapshot().await?.name.as_deref(),
        Some("Placeholder clicked")
    );
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_until_idle(timeout).await?;
    assert_eq!(
        status.snapshot().await?.name.as_deref(),
        Some("Navigated #previous")
    );
    let next = ui.find_by_id("light-custom-next").await?;
    next.click().await?;
    ui.wait_until_idle(timeout).await?;
    assert_eq!(
        status.snapshot().await?.name.as_deref(),
        Some("Next handler canceled navigation")
    );
    Ok(())
}
