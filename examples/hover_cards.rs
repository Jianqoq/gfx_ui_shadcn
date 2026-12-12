//! Real native source-parity scenarios: timed entry, focus, links, retained body and controlled state.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/hover_card_clipping.rs"]
mod clipping;
#[path = "support/hover_card_fixture.rs"]
mod fixture;
#[path = "support/hover_card_inline.rs"]
mod inline;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::WidgetInit,
        input::{Key, NamedKey},
        lib::tokio::time::sleep,
        macros::app,
        semantics::{AutomationSnapshot, AutomationValue},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode},
};
use std::time::Duration;
fn env(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}
fn kind() -> &'static str {
    match env("SHADCN_KIND", "default").as_str() {
        "controlled" => "controlled",
        "veto" => "veto",
        "placeholder" => "placeholder",
        "timed-close" => "timed-close",
        "focus-switch" => "focus-switch",
        "inline" => "inline",
        "clipping" => "clipping",
        _ => "default",
    }
}
fn style() -> Style {
    if env("SHADCN_STYLE", "nova") == "vega" {
        Style::Vega
    } else {
        Style::Nova
    }
}
fn mode() -> Mode {
    if env("SHADCN_MODE", "light") == "dark" {
        Mode::Dark
    } else {
        Mode::Light
    }
}
impl WidgetInit for fixture::Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}
fn value<'a>(snapshot: &'a AutomationSnapshot, id: &'a str) -> Option<&'a str> {
    snapshot
        .unique_node_by_automation_id(id)
        .and_then(|n| match &n.value {
            Some(AutomationValue::Text(value)) => Some(value.as_str()),
            _ => None,
        })
}
fn reading(action: &str, snapshot: &AutomationSnapshot) -> anyhow::Result<serde_json::Value> {
    let popup = value(snapshot, "open") == Some("true")
        && snapshot.unique_node_by_automation_id("content").is_some();
    Ok(
        serde_json::json!({"action":action,"focused":snapshot.nodes.iter().find(|n|n.focused).and_then(|n|n.automation_id.as_deref()),"popup":popup,"counter":if popup {value(snapshot,"counter")} else {None},"events":serde_json::from_str::<serde_json::Value>(value(snapshot,"events").unwrap())?,"complete":serde_json::from_str::<serde_json::Value>(value(snapshot,"completed").unwrap())?,"navigations":value(snapshot,"navigation").unwrap().parse::<u32>()?}),
    )
}
fn scenario() -> AutomationScenario {
    let style = env("SHADCN_STYLE", "nova");
    let mode = env("SHADCN_MODE", "light");
    let kind = kind();
    AutomationScenario::new("native-hover-card").step("source PreviewCard inputs", move |ui| {
        let style = style.clone();
        let mode = mode.clone();
        async move {
            let source: Vec<serde_json::Value> =
                serde_json::from_str(include_str!("../tests/fixtures/hover-cards-browser.json"))?;
            let expected = source
                .iter()
                .find(|s| s["style"] == style && s["mode"] == mode && s["kind"] == kind)
                .ok_or_else(|| anyhow::anyhow!("source HoverCard case missing"))?;
            let prefix = format!("artifacts/native-hover-cards-{style}-{mode}-{kind}");
            let mut readings = Vec::new();
            let mut body = None;
            ui.wait_for_id("trigger").visible().await?;
            ui.move_mouse((950.0, 700.0)).await?;
            for step in expected["steps"].as_array().unwrap() {
                let action = step["action"].as_str().unwrap();
                match action {
                    "initial" => ui.find_by_id("outside").await?.focus().await?,
                    "hover-open" => {
                        if kind == "timed-close" {
                            ui.move_mouse((150.0, 96.0)).await?;
                        } else {
                            ui.move_mouse((150.0, 96.0)).await?;
                            sleep(Duration::from_millis(100)).await;
                            assert!(
                                ui.semantics_snapshot()
                                    .await?
                                    .unique_node_by_automation_id("content")
                                    .is_none()
                            );
                            ui.move_mouse((175.0, 96.0)).await?;
                            sleep(Duration::from_millis(230)).await;
                            assert!(
                                ui.semantics_snapshot()
                                    .await?
                                    .unique_node_by_automation_id("content")
                                    .is_none()
                            );
                            ui.move_mouse((190.0, 96.0)).await?;
                            sleep(Duration::from_millis(350)).await;
                            if kind == "default" || kind == "placeholder" {
                                assert!(
                                    ui.semantics_snapshot()
                                        .await?
                                        .unique_node_by_automation_id("content")
                                        .is_some(),
                                    "entry delay must not restart on motion"
                                );
                            }
                        }
                    }
                    "popup" => {
                        let snapshot = ui.semantics_snapshot().await?;
                        let b = snapshot
                            .unique_node_by_automation_id("content")
                            .unwrap()
                            .bounds;
                        ui.move_mouse((b.x + b.width / 2.0, b.y + 8.0)).await?;
                        sleep(Duration::from_millis(80)).await;
                    }
                    "action" => ui.find_by_id("action").await?.click().await?,
                    "reference-click" => ui.find_by_id("trigger").await?.click().await?,
                    "switch" => ui.move_mouse((750.0, 536.0)).await?,
                    "escape" => ui.press_key(Key::Named(NamedKey::Escape)).await?,
                    "leave" => {
                        ui.move_mouse((950.0, 700.0)).await?;
                        sleep(Duration::from_millis(380)).await;
                    }
                    "focus-reset" | "blur" => ui.find_by_id("outside").await?.focus().await?,
                    "focus-wait" => {
                        ui.find_by_id("trigger").await?.focus().await?;
                        sleep(Duration::from_millis(100)).await;
                    }
                    "focus-open" => {
                        if kind == "veto" {
                            ui.find_by_id("trigger").await?.focus().await?;
                            sleep(Duration::from_millis(650)).await;
                        } else {
                            sleep(Duration::from_millis(550)).await;
                        }
                    }
                    "focus-switch" => ui.find_by_id("second").await?.focus().await?,
                    "blur-trigger" => ui.find_by_id("outside").await?.focus().await?,
                    "close-wait" => {
                        ui.move_mouse((950.0, 700.0)).await?;
                        sleep(Duration::from_millis(100)).await;
                    }
                    "close-done" => sleep(Duration::from_millis(320)).await,
                    "focus-popup" => ui.find_by_id("action").await?.focus().await?,
                    "external-open" | "external-close" => {
                        ui.find_by_id("control").await?.click().await?
                    }
                    "outside" => ui.find_by_id("outside").await?.click().await?,
                    _ => anyhow::bail!("unknown HoverCard source action {action}"),
                }
                ui.wait_for_id("phase")
                    .value(if step["popup"] == true {
                        "open"
                    } else {
                        "closed"
                    })
                    .await?;
                for _ in 0..3 {
                    ui.render_frame().await?;
                }
                let snapshot = ui.semantics_snapshot().await?;
                if action == "hover-open" && kind == "default" {
                    body = snapshot.unique_node_by_automation_id("body").map(|n| n.id);
                    std::fs::write(
                        format!("{prefix}.json"),
                        serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                    )?;
                    ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                }
                if step["popup"] == true && body.is_none() {
                    body = snapshot.unique_node_by_automation_id("body").map(|n| n.id);
                }
                if action == "switch" || action == "focus-switch" {
                    assert_eq!(
                        snapshot.unique_node_by_automation_id("body").map(|n| n.id),
                        body,
                        "switching triggers keeps authored body state"
                    );
                }
                readings.push(reading(action, &snapshot)?);
            }
            std::fs::write(
                format!("{prefix}-state.json"),
                serde_json::to_string_pretty(&readings)?,
            )?;
            for (actual, expected) in readings.iter().zip(expected["steps"].as_array().unwrap()) {
                anyhow::ensure!(
                    actual == expected,
                    "HoverCard at {}: actual={} expected={}",
                    actual["action"],
                    actual,
                    expected
                );
            }
            if matches!(kind, "default" | "placeholder") {
                let before = ui.semantics_snapshot().await?;
                let count = value(&before, "navigation").unwrap().parse::<u32>()?;
                let trigger = ui.find_by_id("trigger").await?;
                if kind == "default" {
                    trigger.focus().await?;
                }
                ui.invoke_command("veto-trigger").await?;
                for expected in [count, count + 1] {
                    if kind == "placeholder" {
                        trigger.click().await?;
                    } else {
                        ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    }
                    let tree = ui.semantics_snapshot().await?;
                    assert_eq!(
                        value(&tree, "navigation").unwrap().parse::<u32>()?,
                        expected
                    );
                }
            }
            Ok(())
        }
    })
}
fn main() -> anyhow::Result<()> {
    if kind() == "clipping" {
        return clipping::run();
    }
    let mut window = Window::new(WindowConfig {
        title: "Native shadcn HoverCard".into(),
        width: 960,
        height: 720,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            if kind() == "inline" {
                inline::scenario()
            } else {
                scenario()
            },
        );
    }
    AppRunner::new(Demo { window }).run(())
}
