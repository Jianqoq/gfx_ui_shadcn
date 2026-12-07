//! Real native Table geometry, pointer hover and retained cell identities.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/table_dual_scroll.rs"]
mod dual_scroll;
#[path = "support/table_fixture.rs"]
mod fixture;
#[path = "support/table_keyboard.rs"]
mod keyboard;
#[path = "support/table_nested_scroll.rs"]
mod nested_scroll;
#[path = "support/table_scrollbar.rs"]
mod scrollbar;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
        input::MouseButton,
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::time::Duration;
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        fixture::populate(
            &mut self.root,
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        )?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Table".into(),
        width: 1040,
        height: fixture::viewport_height(),
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            "vega"
        } else {
            "nova"
        };
        std::fs::create_dir_all("artifacts")?;
        let scenario = gfx_ui::automation::AutomationScenario::new("native-tables").step(
            "source table geometry and noninteractive row hover",
            move |ui| async move {
                let name = fixture::capture_name();
                if name == "table-dual-scroll" {
                    return dual_scroll::run(&ui, style).await;
                }
                if name == "table-nested-scroll" {
                    return nested_scroll::run(&ui, style).await;
                }
                if name == "table-scrollbar" {
                    ui.wait_for_id("light-keyboard-before").visible().await?;
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    return scrollbar::run(&ui, style).await;
                }
                if name == "table-keyboard" {
                    ui.wait_for_id("light-keyboard-before").visible().await?;
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    return keyboard::run(&ui, style).await;
                }
                let case = match name {
                    "table-controls" => "light-control-states-head-0-control",
                    "table-sections" => "light-section-order-first-header-cell-0-0",
                    "table-spans" => "light-span-mixed-cell-0-0",
                    "table-rtl" => "light-rtl-overflow-table",
                    "table-columns" => "light-columns-pixels-table",
                    "table-column-paint" => "light-paint-origin-table",
                    "table-mixed-flow" => "light-mixed-overlay-table",
                    "table-column-collapse" => "light-collapse-open-table",
                    "table-sizing" => "light-sizing-preferred-table",
                    "table-block-sizing" => "light-height-grid-table",
                    "table-caption-sizing" => "light-caption-word-table",
                    "table-cell-wrapping" => "light-wrap-normal-table",
                    "table-header-roles" => "light-neighbor-data-0",
                    _ => "light-default-cell-0-0",
                };
                ui.wait_for_id(case).visible().await?;
                ui.move_mouse((1000.0, 1050.0)).await?;
                // Present the text and its measured tracks before reading the same window's boxes.
                let screenshot = ui.screenshot_full().await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let before = ui.semantics_snapshot().await?;
                for mode in ["light", "dark"] {
                    for node in fixture::cases().as_array().unwrap() {
                        let name = format!("{mode}-{}-table", node["id"].as_str().unwrap());
                        let expected = fixture::row_count(node);
                        let table = before.unique_node_by_automation_id(&name).unwrap();
                        assert_eq!(table.role, gfx_ui::semantics::SemanticRole::Table);
                        assert_eq!(table.item_count, Some(expected));
                    }
                }
                for node in before.nodes.iter().filter(|n| {
                    n.automation_id.as_ref().is_some_and(|id| {
                        !id.ends_with("-control")
                            && (id.contains("-row-")
                                || id.contains("-cell-")
                                || id.contains("-head-"))
                    })
                }) {
                    assert!(
                        !node.focusable && !node.invokable,
                        "plain table parts never imply a grid control"
                    );
                }
                std::fs::write(
                    format!("artifacts/native-{name}-{style}.json"),
                    serde_json::to_string_pretty(&capture::metrics(&before))?,
                )?;
                screenshot.save(format!("artifacts/native-{name}-{style}.png"))?;
                if name == "table-mixed-flow" {
                    for mode in ["light", "dark"] {
                        let id = format!("{mode}-mixed-control-body-cell-0-0-details-control");
                        let original = before.unique_node_by_automation_id(&id).unwrap();
                        assert_eq!(original.expanded, Some(false));
                        assert!(original.focusable && original.invokable);
                        ui.find_by_id(&id).await?.click().await?;
                        ui.wait_until_idle(Duration::from_secs(2)).await?;
                        let updated = ui.semantics_snapshot().await?;
                        let expanded = updated.unique_node_by_automation_id(&id).unwrap();
                        assert_eq!(expanded.expanded, Some(true));
                        assert_eq!(expanded.id, original.id);
                        assert_eq!(expanded.bounds, original.bounds);
                    }
                    return Ok(());
                }
                if name == "table-column-paint" {
                    for mode in ["light", "dark"] {
                        ui.find_by_id(&format!("{mode}-paint-scroll-viewport"))
                            .await?
                            .scroll(-2.0, 0.0)
                            .await?;
                    }
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let scrolled = ui.semantics_snapshot().await?;
                    for mode in ["light", "dark"] {
                        let id = format!("{mode}-paint-scroll-table");
                        let old = before.unique_node_by_automation_id(&id).unwrap();
                        let new = scrolled.unique_node_by_automation_id(&id).unwrap();
                        assert_eq!(old.id, new.id);
                        assert!((new.bounds.x - old.bounds.x + 80.0).abs() < 0.001);
                    }
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-{name}-{style}-scroll.png"))?;
                    std::fs::write(
                        format!("artifacts/native-{name}-{style}-scroll.json"),
                        serde_json::to_string_pretty(&capture::metrics(&scrolled))?,
                    )?;
                    return Ok(());
                }
                if name == "table-column-collapse" {
                    for mode in ["light", "dark"] {
                        let cell_id = format!("{mode}-collapse-interaction-body-cell-1-0");
                        let id = format!("{cell_id}-control");
                        let cell = before
                            .unique_node_by_automation_id(&cell_id)
                            .unwrap()
                            .bounds;
                        let button = before.unique_node_by_automation_id(&id).unwrap();
                        let y = button.bounds.y + button.bounds.height / 2.0;
                        let outside = cell.x + cell.width + 4.0;
                        assert!(outside < button.bounds.x + button.bounds.width);
                        ui.click((outside, y), MouseButton::Left).await?;
                        let frame = ui.semantics_snapshot().await?;
                        let unchanged = frame.unique_node_by_automation_id(&id).unwrap();
                        assert_eq!(unchanged.id, button.id);
                        assert_eq!(unchanged.expanded, Some(true));
                        ui.click((button.bounds.x + 16.0, y), MouseButton::Left)
                            .await?;
                        let frame = ui.semantics_snapshot().await?;
                        assert_eq!(
                            frame.unique_node_by_automation_id(&id).unwrap().expanded,
                            Some(false)
                        );
                        let collapsed =
                            format!("{mode}-collapse-interaction-body-cell-2-1-control");
                        let control = before.unique_node_by_automation_id(&collapsed).unwrap();
                        let bounds = control.bounds;
                        ui.click(
                            (bounds.x + 16.0, bounds.y + bounds.height / 2.0),
                            MouseButton::Left,
                        )
                        .await?;
                        let frame = ui.semantics_snapshot().await?;
                        let updated = frame.unique_node_by_automation_id(&collapsed).unwrap();
                        assert_eq!(updated.id, control.id);
                        assert_eq!(updated.expanded, Some(true));
                    }
                    return Ok(());
                }
                if name == "table-caption-sizing" {
                    for mode in ["light", "dark"] {
                        ui.find_by_id(&format!("{mode}-caption-word-viewport"))
                            .await?
                            .scroll(-2.0, 0.0)
                            .await?;
                    }
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let scrolled = ui.semantics_snapshot().await?;
                    for mode in ["light", "dark"] {
                        for part in ["table", "caption", "body-row-0"] {
                            let id = format!("{mode}-caption-word-{part}");
                            let old = before.unique_node_by_automation_id(&id).unwrap();
                            let new = scrolled.unique_node_by_automation_id(&id).unwrap();
                            assert_eq!(old.id, new.id);
                            assert!((old.bounds.x - new.bounds.x - 80.0).abs() < 0.001);
                            assert_eq!(old.bounds.width, new.bounds.width);
                        }
                    }
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-{name}-{style}-scroll.png"))?;
                    std::fs::write(
                        format!("artifacts/native-{name}-{style}-scroll.json"),
                        serde_json::to_string_pretty(&capture::metrics(&scrolled))?,
                    )?;
                    return Ok(());
                }
                if name == "table-rtl" {
                    for mode in ["light", "dark"] {
                        ui.find_by_id(&format!("{mode}-rtl-overflow-viewport"))
                            .await?
                            .scroll(2.0, 0.0)
                            .await?;
                        ui.find_by_id(&format!("{mode}-rtl-local-viewport"))
                            .await?
                            .scroll(-2.0, 0.0)
                            .await?;
                    }
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let scrolled = ui.semantics_snapshot().await?;
                    for mode in ["light", "dark"] {
                        for (fixture, displacement) in
                            [("rtl-overflow", 80.0), ("rtl-local", -80.0)]
                        {
                            let id = format!("{mode}-{fixture}-table");
                            let old = before.unique_node_by_automation_id(&id).unwrap();
                            let new = scrolled.unique_node_by_automation_id(&id).unwrap();
                            assert_eq!(old.id, new.id);
                            assert!((new.bounds.x - old.bounds.x - displacement).abs() < 0.001);
                            assert_eq!(old.bounds.width, new.bounds.width);
                        }
                    }
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-{name}-{style}-scroll.png"))?;
                    std::fs::write(
                        format!("artifacts/native-{name}-{style}-scroll.json"),
                        serde_json::to_string_pretty(&capture::metrics(&scrolled))?,
                    )?;
                    return Ok(());
                }
                if name == "table-controls" {
                    for mode in ["light", "dark"] {
                        for row in [0, 1] {
                            let id = format!("{mode}-control-states-cell-{row}-2-control");
                            ui.find_by_id(&id).await?.click().await?;
                            let snapshot = ui.semantics_snapshot().await?;
                            let button = snapshot.unique_node_by_automation_id(&id).unwrap();
                            assert_eq!(button.expanded, Some(true));
                            let row = format!("{mode}-control-states-row-{row}");
                            let initial = before.unique_node_by_automation_id(&row).unwrap();
                            let current = snapshot.unique_node_by_automation_id(&row).unwrap();
                            assert_eq!(current.id, initial.id);
                            assert_eq!(current.bounds, initial.bounds);
                        }
                    }
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-{name}-{style}-open.png"))?;
                    for mode in ["light", "dark"] {
                        let id = format!("{mode}-control-states-cell-0-2-control");
                        ui.find_by_id(&id).await?.click().await?;
                        let snapshot = ui.semantics_snapshot().await?;
                        let button = snapshot.unique_node_by_automation_id(&id).unwrap();
                        assert_eq!(button.expanded, Some(false));
                    }
                    ui.move_mouse((1000.0, 1050.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-{name}-{style}-closed.png"))?;
                }
                if name != "tables" {
                    return Ok(());
                }
                let row = before
                    .unique_node_by_automation_id("light-default-row-0")
                    .unwrap();
                ui.move_mouse((row.bounds.x + 10.0, row.bounds.y + 10.0))
                    .await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let after = ui.semantics_snapshot().await?;
                assert_eq!(
                    row.id,
                    after
                        .unique_node_by_automation_id("light-default-row-0")
                        .unwrap()
                        .id
                );
                assert_eq!(
                    row.bounds,
                    after
                        .unique_node_by_automation_id("light-default-row-0")
                        .unwrap()
                        .bounds
                );
                ui.screenshot_full()
                    .await?
                    .save(format!("artifacts/native-tables-{style}-hover.png"))?;
                ui.find_by_id("light-narrow-viewport")
                    .await?
                    .scroll(-2.0, 0.0)
                    .await?;
                ui.move_mouse((1000.0, 1050.0)).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let scrolled = ui.semantics_snapshot().await?;
                let old = before
                    .unique_node_by_automation_id("light-narrow-table")
                    .unwrap();
                let new = scrolled
                    .unique_node_by_automation_id("light-narrow-table")
                    .unwrap();
                assert_eq!(old.id, new.id);
                assert!((new.bounds.x - old.bounds.x + 80.0).abs() < 0.001);
                assert_eq!(old.bounds.width, new.bounds.width);
                ui.screenshot_full()
                    .await?
                    .save(format!("artifacts/native-tables-{style}-scroll.png"))?;
                std::fs::write(
                    format!("artifacts/native-tables-{style}-scroll.json"),
                    serde_json::to_string_pretty(&capture::metrics(&scrolled))?,
                )?;
                Ok(())
            },
        );
        window = window.spawn_automation_test(1, scenario);
    }
    AppRunner::new(Demo { window }).run(())
}
