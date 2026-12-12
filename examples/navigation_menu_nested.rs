//! Native DX12 keyboard, focus, and close cascade for a portaled nested Navigation Menu.
#[path = "../tests/support/navigation_menu_nested.rs"]
mod fixture;

use fixture::{Cancel, EVENTS, NestedScene};
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, NamedKey},
        macros::app,
        motion::MotionPolicy,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::time::Duration;

struct Case {
    style: String,
    mode: String,
    cancel: String,
}
impl Case {
    fn current() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            cancel: std::env::var("SHADCN_NAVIGATION_CANCEL").unwrap_or_default(),
        }
    }

    fn path(&self) -> String {
        let cancel = if self.cancel.is_empty() {
            "normal"
        } else {
            &self.cancel
        };
        format!(
            "artifacts/native-navigation-menu-nested-{}-{}-{cancel}",
            self.style, self.mode
        )
    }
}

impl WidgetInit for NestedScene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let theme = Theme::new(
            if case.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if case.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            theme.motion.set(MotionPolicy::Instant);
        }
        let cancel = match case.cancel.as_str() {
            "primary" => Cancel::Primary,
            "nested" => Cancel::Nested,
            _ => Cancel::Neither,
        };
        self.configure(ctx, &theme, cancel, false, false).map(drop)
    }
}

async fn record(ui: &UiAutomation, phase: &str) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let find = |id| {
        snapshot
            .nodes
            .iter()
            .find(|n| n.visible && n.automation_id.as_deref() == Some(id))
    };
    let focus = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.as_deref());
    let nodes: Vec<_> = snapshot
        .nodes
        .iter()
        .filter_map(|node| {
            let id = node.automation_id.as_deref()?;
            let b = node.bounds;
            node.visible.then(|| {
                json!({"id": id, "box": {
                    "x": b.x, "y": b.y, "width": b.width, "height": b.height,
                }})
            })
        })
        .collect();
    Ok(json!({
        "phase": phase, "focus": focus,
        "primary": find("primary").map(|n| format!("{:?}", n.role)),
        "nested": find("nested").map(|n| format!("{:?}", n.role)),
        "expanded": [
            find("browse").and_then(|n| n.expanded).unwrap_or(false),
            find("versions").and_then(|n| n.expanded).unwrap_or(false),
        ],
        "events": &*EVENTS.lock().unwrap(),
        "nodes": nodes,
    }))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let path = case.path();
    ui.wait_for_id("browse").visible().await?;
    let mut phases = Vec::new();
    let restored = match case.cancel.as_str() {
        "nested" => "history",
        "primary" => "versions",
        _ => "browse",
    };
    for (phase, target, key, focus) in [
        (
            "outer-open",
            Some("browse"),
            NamedKey::ArrowDown,
            "overview",
        ),
        (
            "nested-right",
            Some("versions"),
            NamedKey::ArrowRight,
            "settings",
        ),
        ("nested-down", None, NamedKey::ArrowDown, "support"),
        ("outer-wrap-forward", None, NamedKey::ArrowDown, "overview"),
        ("outer-wrap-back", None, NamedKey::ArrowUp, "support"),
        ("nested-enter", Some("versions"), NamedKey::Enter, "current"),
        ("nested-wrap-back", None, NamedKey::ArrowLeft, "history"),
        ("nested-wrap-forward", None, NamedKey::ArrowRight, "current"),
        ("keep-open", Some("current"), NamedKey::Enter, "current"),
        ("nested-escape", None, NamedKey::Escape, "versions"),
        (
            "nested-reopen",
            Some("versions"),
            NamedKey::Enter,
            "current",
        ),
        ("cascade-close", Some("history"), NamedKey::Enter, restored),
    ] {
        if let Some(id) = target {
            ui.find_by_id(id).await?.focus().await?;
        }
        ui.press_key(Key::Named(key)).await?;
        // Opening a lazy panel commits its child before a later layout can transfer focus.
        ui.wait_for_id(focus).focused(true).await?;
        phases.push(record(&ui, phase).await?);
        if case.cancel.is_empty() && phase == "nested-enter" {
            ui.screenshot_full().await?.save(format!("{path}.png"))?;
        }
        if case.cancel.is_empty()
            && case.style == "nova"
            && case.mode == "light"
            && phase == "nested-right"
        {
            ui.screenshot_full()
                .await?
                .save(format!("{path}-settings.png"))?;
        }
    }
    let report =
        json!({ "style": case.style, "mode": case.mode, "cancel": case.cancel, "phases": phases });
    std::fs::write(
        format!("{path}.json"),
        serde_json::to_string_pretty(&report)? + "\n",
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<NestedScene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Nested Navigation Menu".into(),
        width: 760,
        height: 540,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-navigation-menu-nested")
                .step("Nested keyboard routes", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
