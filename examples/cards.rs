//! Actual native Card acceptance, driven by the same trees as reference/cards.tsx.
#[path = "support/card_fixture.rs"]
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
    fn init(self: &mut Box<Self>, _ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let group = std::env::var("SHADCN_CARD_GROUP").unwrap_or_else(|_| "composition".into());
        fixture::populate(&mut self.root, style, &group)?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Card parts".into(),
        width: 1040,
        height: 1000,
        pixel_align: false,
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
        let group = std::env::var("SHADCN_CARD_GROUP").unwrap_or_else(|_| "composition".into());
        let first = format!(
            "light-{}",
            fixture::cases()[&group][0]["id"].as_str().unwrap()
        );
        std::fs::create_dir_all("artifacts")?;
        let scenario = gfx_ui::automation::AutomationScenario::new("native-cards").step(
            "official composable Card geometry and native paint",
            move |ui| {
                let first = first.clone();
                let group = group.clone();
                async move {
                    ui.wait_for_id(&first).visible().await?;
                    ui.move_mouse((1020.0, 980.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    std::fs::write(
                        format!("artifacts/native-cards-{style}-{group}.json"),
                        serde_json::to_string_pretty(&metrics(&snapshot))?,
                    )?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-cards-{style}-{group}.png"))?;
                    if group == "composition" {
                        let action = snapshot
                            .unique_node_by_automation_id("light-default-edit")
                            .unwrap();
                        assert!(action.focusable && action.invokable);
                        let title = snapshot
                            .unique_node_by_automation_id("light-default-title")
                            .unwrap();
                        assert_eq!(title.heading_level, None);
                        ui.find_by_id("light-default-edit").await?.click().await?;
                        let clicked = ui.semantics_snapshot().await?;
                        assert!(
                            clicked
                                .unique_node_by_automation_id("light-default-edit")
                                .unwrap()
                                .focused
                        );
                    }
                    Ok(())
                }
            },
        );
        window = window.spawn_automation_test(1, scenario);
    }
    AppRunner::new(Demo { window }).run(())
}

fn metrics(snapshot: &gfx_ui::semantics::AutomationSnapshot) -> Vec<serde_json::Value> {
    snapshot
        .nodes
        .iter()
        .filter_map(|node| {
            node.automation_id.as_ref().map(|id| {
                let bounds = node.bounds;
                serde_json::json!({
                    "id": id,
                    "box": {
                        "x": bounds.x, "y": bounds.y,
                        "width": bounds.width, "height": bounds.height,
                    },
                    "heading": node.heading_level,
                    "focusable": node.focusable,
                    "invokable": node.invokable,
                })
            })
        })
        .collect()
}
