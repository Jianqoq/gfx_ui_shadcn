//! Real native Table geometry, pointer hover and retained cell identities.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/table_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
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
        height: 1100,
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
                let spans = fixture::row_spans();
                let case = if spans {
                    "light-span-mixed-cell-0-0"
                } else {
                    "light-default-cell-0-0"
                };
                let report = if spans {
                    "native-table-spans"
                } else {
                    "native-tables"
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
                        let expected = 1
                            + node["rows"].as_array().unwrap().len()
                            + node["secondRows"].as_array().map_or(0, Vec::len)
                            + usize::from(node.get("footer").is_some());
                        let table = before.unique_node_by_automation_id(&name).unwrap();
                        assert_eq!(table.role, gfx_ui::semantics::SemanticRole::Table);
                        assert_eq!(table.item_count, Some(expected));
                    }
                }
                for node in before.nodes.iter().filter(|n| {
                    n.automation_id.as_ref().is_some_and(|id| {
                        id.contains("-row-") || id.contains("-cell-") || id.contains("-head-")
                    })
                }) {
                    assert!(
                        !node.focusable && !node.invokable,
                        "plain table parts never imply a grid control"
                    );
                }
                std::fs::write(
                    format!("artifacts/{report}-{style}.json"),
                    serde_json::to_string_pretty(&capture::metrics(&before))?,
                )?;
                screenshot.save(format!("artifacts/{report}-{style}.png"))?;
                if spans {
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
