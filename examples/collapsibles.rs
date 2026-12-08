//! Actual native pointer/keyboard and retained-state acceptance for the source Collapsible.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/collapsible_fixture.rs"]
mod fixture;
#[path = "collapsibles/width_capture.rs"]
mod width;
use fixture::Story;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::DynChildren,
        input::{Key, MouseButton, NamedKey},
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::{sync::atomic::Ordering, time::Duration};
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}
impl WidgetInit for Scene {
    type Args<'a> = Story;
    fn init(self: &mut Box<Self>, _ctx: &mut BuildContext, story: Story) -> anyhow::Result<()> {
        fixture::populate(&mut self.root, style(), &story)?;
        if std::env::var_os("SHADCN_TEST_DISCLOSURE_TOUCH").is_some() {
            use gfx_ui::semantics::{AutomationValue, SemanticValue};
            self.root
                .automation_id("collapsible-touch-events")
                .semantic_value(SemanticValue::computed(move || {
                    let events = story.events.lock().unwrap();
                    AutomationValue::Text(serde_json::to_string(&*events).unwrap())
                }));
        }
        Ok(())
    }
}
fn style() -> Style {
    if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    }
}
#[app(hierarchy:window,args:Story)]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let story = Story::default();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Collapsible".into(),
        width: 920,
        height: 900,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if fixture::width::enabled() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-collapsible-width")
                .step("Sample the rendered width transition", width::capture),
        );
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if style() == Style::Nova {
            "nova"
        } else {
            "vega"
        };
        std::fs::create_dir_all("artifacts")?;
        let test = story.clone();
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-collapsible").step(
                "native disclosure and retained body interaction",
                move |ui| {
                    let story = test.clone();
                    async move {
                        ui.wait_for_id("light-veto-trigger").visible().await?;
                        ui.move_mouse((900.0, 880.0)).await?;
                        ui.wait_until_idle(Duration::from_secs(2)).await?;
                        let snapshot = ui.semantics_snapshot().await?;
                        let mut rows = capture::metrics(&snapshot);
                        for row in &mut rows {
                            let id = row["id"].as_str().unwrap().to_owned();
                            let n = snapshot.unique_node_by_automation_id(&id).unwrap();
                            row["expanded"] = serde_json::json!(n.expanded);
                            row["disabled"] = serde_json::json!(n.disabled);
                        }
                        std::fs::write(
                            format!("artifacts/native-collapsible-{style}.json"),
                            serde_json::to_string_pretty(&rows)?,
                        )?;
                        ui.screenshot_full()
                            .await?
                            .save(format!("artifacts/native-collapsible-{style}.png"))?;
                        assert_eq!(
                            story.mounts.lock().unwrap()["light-default"].load(Ordering::SeqCst),
                            0
                        );
                        assert_eq!(
                            story.mounts.lock().unwrap()["light-retained"].load(Ordering::SeqCst),
                            1
                        );
                        assert_eq!(
                            story.mounts.lock().unwrap()["light-found"].load(Ordering::SeqCst),
                            1
                        );
                        ui.find_by_id("light-default-trigger")
                            .await?
                            .click()
                            .await?;
                        ui.wait_for_id("light-default-increment").visible().await?;
                        ui.find_by_id("light-default-increment")
                            .await?
                            .click()
                            .await?;
                        assert_eq!(
                            ui.semantics_snapshot()
                                .await?
                                .unique_node_by_automation_id("light-default-counter")
                                .unwrap()
                                .name
                                .as_deref(),
                            Some("1")
                        );
                        ui.find_by_id("light-default-trigger")
                            .await?
                            .click()
                            .await?;
                        ui.wait_until_idle(Duration::from_secs(2)).await?;
                        assert!(!ui.semantics_snapshot().await?.nodes.iter().any(|n| {
                            n.automation_id.as_deref() == Some("light-default-counter")
                        }));
                        ui.find_by_id("light-default-trigger")
                            .await?
                            .click()
                            .await?;
                        ui.wait_for_id("light-default-counter").visible().await?;
                        assert_eq!(
                            ui.semantics_snapshot()
                                .await?
                                .unique_node_by_automation_id("light-default-counter")
                                .unwrap()
                                .name
                                .as_deref(),
                            Some("0")
                        );
                        ui.find_by_id("light-retained-trigger")
                            .await?
                            .click()
                            .await?;
                        ui.wait_for_id("light-retained-increment").visible().await?;
                        ui.find_by_id("light-retained-increment")
                            .await?
                            .click()
                            .await?;
                        ui.find_by_id("light-retained-trigger")
                            .await?
                            .click()
                            .await?;
                        ui.find_by_id("light-retained-trigger")
                            .await?
                            .click()
                            .await?;
                        ui.wait_for_id("light-retained-counter").visible().await?;
                        assert_eq!(
                            ui.semantics_snapshot()
                                .await?
                                .unique_node_by_automation_id("light-retained-counter")
                                .unwrap()
                                .name
                                .as_deref(),
                            Some("1")
                        );
                        assert_eq!(
                            story.mounts.lock().unwrap()["light-retained"].load(Ordering::SeqCst),
                            1
                        );
                        ui.find_by_id("light-found-find").await?.click().await?;
                        ui.wait_for_id("light-found-counter").visible().await?;
                        let snapshot = ui.semantics_snapshot().await?;
                        let b = snapshot
                            .unique_node_by_automation_id("light-disabled-trigger")
                            .unwrap()
                            .bounds;
                        ui.mouse_down_at(
                            (b.x + b.width / 2.0, b.y + b.height / 2.0),
                            MouseButton::Left,
                        )
                        .await?;
                        ui.mouse_up(MouseButton::Left).await?;
                        assert!(!is_open(&ui, "light-disabled").await?);
                        ui.find_by_id("light-disabled-trigger")
                            .await?
                            .focus()
                            .await?;
                        ui.press_key(Key::Named(NamedKey::Enter)).await?;
                        ui.press_key(Key::Named(NamedKey::Space)).await?;
                        assert!(!is_open(&ui, "light-disabled").await?);
                        ui.find_by_id("light-override-trigger")
                            .await?
                            .click()
                            .await?;
                        assert!(is_open(&ui, "light-override").await?);
                        ui.find_by_id("light-controlled-trigger")
                            .await?
                            .click()
                            .await?;
                        assert!(!is_open(&ui, "light-controlled").await?);
                        ui.find_by_id("light-veto-trigger").await?.click().await?;
                        assert!(!is_open(&ui, "light-veto").await?);
                        ui.find_by_id("light-default-trigger")
                            .await?
                            .focus()
                            .await?;
                        ui.press_key(Key::Named(NamedKey::Enter)).await?;
                        assert!(!is_open(&ui, "light-default").await?);
                        ui.press_key(Key::Named(NamedKey::Space)).await?;
                        assert!(is_open(&ui, "light-default").await?);
                        std::fs::write(
                            format!("artifacts/native-collapsible-events-{style}.json"),
                            serde_json::to_string_pretty(&*story.events.lock().unwrap())?,
                        )?;
                        Ok(())
                    }
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(story)
}

async fn is_open(ui: &gfx_ui::automation::UiAutomation, id: &str) -> anyhow::Result<bool> {
    let snapshot = ui.semantics_snapshot().await?;
    Ok(snapshot
        .unique_node_by_automation_id(&format!("{id}-trigger"))
        .unwrap()
        .expanded
        == Some(true))
}
