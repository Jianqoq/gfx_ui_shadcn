//! Actual native Card acceptance, driven by the same trees as reference/cards.tsx.
#[path = "support/capture.rs"]
mod capture;
use capture::metrics;
#[path = "support/card_fixture.rs"]
mod fixture;
#[path = "../tests/support/frames.rs"]
mod frames;
#[path = "support/card_raster.rs"]
mod raster;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::UiAutomation,
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
        input::{Key, NamedKey},
        macros::{app, component},
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::time::Duration;
const WIDTH: u32 = 1040;
const HEIGHT: u32 = 1000;

fn style() -> Style {
    if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    }
}

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
    #[default(StateCell::new(false))]
    raster_saved: StateCell<bool>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let group = std::env::var("SHADCN_CARD_GROUP").unwrap_or_else(|_| "composition".into());
        fixture::populate(&mut self.root, style(), &group)?;
        if raster::enabled() {
            raster::register(self, ctx)?;
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn anchor_metrics(snapshot: &AutomationSnapshot, id: &str) -> anyhow::Result<serde_json::Value> {
    let node =
        fixture::inline_anchor(snapshot, id).ok_or_else(|| anyhow::anyhow!("missing {id}"))?;
    let b = node.bounds;
    Ok(serde_json::json!({
        "id": id,
        "name": node.name,
        "href": node.url,
        "box": {"x": b.x, "y": b.y, "width": b.width, "height": b.height},
    }))
}

async fn capture_inline(
    ui: &UiAutomation,
    snapshot: &AutomationSnapshot,
    style: &str,
) -> anyhow::Result<()> {
    let mut anchors = Vec::new();
    for mode in ["light", "dark"] {
        for part in ["inline-link", "inline-placeholder"] {
            let id = format!("{mode}-{part}");
            anchors.push(anchor_metrics(snapshot, &id)?);
        }
    }
    let links = ui.find_all_by_role(SemanticRole::Link).await?;
    anyhow::ensure!(links.len() == 2);
    let light = ui.find_by_id("light-inline-panel").await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    anyhow::ensure!(links[0].is_focused().await?);
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    anyhow::ensure!(light.snapshot().await?.value == Some(AutomationValue::Number(0.0)));
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    anyhow::ensure!(light.snapshot().await?.value == Some(AutomationValue::Number(1.0)));
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    anyhow::ensure!(links[1].is_focused().await?);
    std::fs::write(
        format!("artifacts/native-cards-{style}-inline-anchors.json"),
        serde_json::to_string_pretty(&serde_json::json!({"anchors": anchors, "keyboard": true}))?,
    )?;
    Ok(())
}
async fn capture_spacing(
    ui: &UiAutomation,
    initial: &AutomationSnapshot,
    style: &str,
) -> anyhow::Result<()> {
    let cases = fixture::cases();
    let phases = cases["spacing"][0]["phases"].as_array().unwrap();
    let mut evidence = Vec::new();
    for phase in phases {
        let name = phase["name"].as_str().unwrap();
        for id in phase["press"].as_array().unwrap() {
            ui.find_by_id(id.as_str().unwrap()).await?.click().await?;
        }
        ui.move_mouse((1020.0, 980.0)).await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        for before in &initial.nodes {
            if let Some(id) = before.automation_id.as_deref() {
                let after = snapshot
                    .unique_node_by_automation_id(id)
                    .ok_or_else(|| anyhow::anyhow!("Missing {id} after {name}"))?;
                anyhow::ensure!(after.id == before.id, "Remounted {id} during {name}");
            }
        }
        if phase["screenshot"] == true {
            ui.screenshot_full()
                .await?
                .save(format!("artifacts/native-cards-{style}-spacing-32.png"))?;
        }
        evidence.push(serde_json::json!({"name": name, "boxes": metrics(&snapshot)}));
    }
    std::fs::write(
        format!("artifacts/native-cards-{style}-spacing-phases.json"),
        serde_json::to_string_pretty(&evidence)?,
    )?;
    Ok(())
}

async fn capture_containment(
    ui: &UiAutomation,
    initial: &AutomationSnapshot,
    style: &str,
) -> anyhow::Result<()> {
    let mut phases = Vec::new();
    for (name, control) in [
        ("initial", None),
        ("compact", Some("compact")),
        ("restored", Some("theme")),
    ] {
        if let Some(control) = control {
            ui.find_by_id(&format!("light-query-{control}"))
                .await?
                .click()
                .await?;
            ui.move_mouse((1020.0, 980.0)).await?;
            ui.wait_until_idle(Duration::from_secs(2)).await?;
        }
        let snapshot = ui.semantics_snapshot().await?;
        let mut boxes = Vec::new();
        for mode in ["light", "dark"] {
            let id = format!("{mode}-query-marker");
            let node = snapshot.unique_node_by_automation_id(&id).unwrap();
            let original = initial.unique_node_by_automation_id(&id).unwrap();
            anyhow::ensure!(node.id == original.id, "Container query remounted {id}");
            let header_id = format!("{mode}-query-header");
            let header = snapshot.unique_node_by_automation_id(&header_id).unwrap();
            let compact = name == "compact" && mode == "light";
            let padding = if compact {
                32.0
            } else if style == "nova" {
                16.0
            } else {
                24.0
            };
            let inline_size = 280.0 - 2.0 * padding;
            anyhow::ensure!(header.bounds.width == 280.0);
            anyhow::ensure!(
                node.value == Some(AutomationValue::Number(inline_size)),
                "{style} {name} {mode} reported {:?}, expected {inline_size}",
                node.value
            );
            let b = node.bounds;
            boxes.push(serde_json::json!({
                "id": id,
                "box": {"x": b.x, "y": b.y, "width": b.width, "height": b.height},
                "outerWidth": header.bounds.width,
                "inlineSize": inline_size,
            }));
        }
        if name == "compact" {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-cards-{style}-containment-compact.png"
            ))?;
        }
        phases.push(serde_json::json!({"name": name, "boxes": boxes}));
    }
    anyhow::ensure!(phases[0]["boxes"] == phases[2]["boxes"]);
    std::fs::write(
        format!("artifacts/native-cards-{style}-containment-phases.json"),
        serde_json::to_string_pretty(&phases)?,
    )?;
    Ok(())
}

async fn capture_direction(
    ui: &UiAutomation,
    initial: &AutomationSnapshot,
    style: &str,
) -> anyhow::Result<()> {
    let cases = fixture::cases();
    let order = cases["direction"][0]["focus"].as_array().unwrap();
    let mut anchors = Vec::new();
    let mut keyboard = Vec::new();
    for mode in ["light", "dark"] {
        for name in order {
            let id = format!("{mode}-{}", name.as_str().unwrap());
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let node = snapshot
                .unique_node_by_automation_id(&id)
                .or_else(|| fixture::inline_anchor(&snapshot, &id))
                .ok_or_else(|| anyhow::anyhow!("Missing direction target {id}"))?;
            anyhow::ensure!(node.focused, "Tab did not reach {id}");
            if node.role == SemanticRole::Link {
                anchors.push(anchor_metrics(initial, &id)?);
            }
            keyboard.push(id);
        }
    }
    std::fs::write(
        format!("artifacts/native-cards-{style}-direction-anchors.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"anchors": anchors, "keyboard": keyboard}),
        )?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Card parts".into(),
        width: WIDTH,
        height: HEIGHT,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if style() == Style::Vega {
            "vega"
        } else {
            "nova"
        };
        let group = std::env::var("SHADCN_CARD_GROUP").unwrap_or_else(|_| "composition".into());
        let first = format!(
            "light-{}",
            fixture::group_nodes(&group)?[0]["id"].as_str().unwrap()
        );
        std::fs::create_dir_all("artifacts")?;
        let scenario = gfx_ui::automation::AutomationScenario::new("native-cards").step(
            "official composable Card geometry and native paint",
            move |ui| {
                let first = first.clone();
                let group = group.clone();
                async move {
                    ui.wait_for_id(&first).visible().await?;
                    if raster::enabled() {
                        return raster::drive(&ui).await;
                    }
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
                    } else if group == "inline" {
                        capture_inline(&ui, &snapshot, style).await?;
                    } else if group == "spacing" {
                        capture_spacing(&ui, &snapshot, style).await?;
                    } else if group == "direction" {
                        capture_direction(&ui, &snapshot, style).await?;
                    } else if group == "containment" {
                        capture_containment(&ui, &snapshot, style).await?;
                    }
                    Ok(())
                }
            },
        );
        window = window.spawn_automation_test(1, scenario);
    }
    AppRunner::new(Demo { window })
        .on_message::<raster::Capture>(|_, app, _| raster::save(&mut app.window, style()))
        .run(())
}
