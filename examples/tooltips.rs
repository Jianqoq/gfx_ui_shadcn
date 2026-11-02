//! Actual native Tooltip input acceptance compared step-by-step with the immutable browser.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/tooltip_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, WidgetInit},
        input::{Key, NamedKey},
        macros::{app, component},
        semantics::{AutomationSnapshot, AutomationValue},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode},
    tooltip::{TooltipProvider, TooltipProviderProps},
};
fn env(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}
fn kind() -> &'static str {
    match env("SHADCN_KIND", "default").as_str() {
        "veto" => "veto",
        "controlled" => "controlled",
        "keepOnClick" => "keepOnClick",
        _ => "default",
    }
}
#[component(hierarchy:root,initialize:initialize)]
struct Scene {
    #[child]
    root: TooltipProvider<fixture::Body>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let edge = env("SHADCN_EDGE", "none");
        self.root.configure(
            ctx,
            TooltipProviderProps {
                close_delay: if edge == "no-hover-popup" {
                    std::time::Duration::from_millis(200)
                } else {
                    std::time::Duration::ZERO
                },
                ..Default::default()
            },
        )?;
        self.root.root.configure(
            ctx,
            if env("SHADCN_STYLE", "nova") == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
            if env("SHADCN_MODE", "light") == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            kind(),
            edge == "no-hover-popup",
        )
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn reading(action: &str, snapshot: &AutomationSnapshot) -> anyhow::Result<serde_json::Value> {
    let focused = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.clone());
    let popups: [Option<String>; 2] =
        [("a-popup", "open-a"), ("b-popup", "open-b")].map(|(id, open)| {
            let is_open = snapshot.unique_node_by_automation_id(open).is_some_and(
                |node| matches!(&node.value,Some(AutomationValue::Text(value)) if value=="true"),
            );
            snapshot
                .unique_node_by_automation_id(id)
                .filter(|_| is_open)
                .map(|_| id.to_owned())
        });
    let text = snapshot
        .unique_node_by_automation_id("events")
        .and_then(|n| match &n.value {
            Some(AutomationValue::Text(s)) => Some(s.as_str()),
            _ => None,
        })
        .ok_or_else(|| anyhow::anyhow!("Tooltip event log missing"))?;
    Ok(
        serde_json::json!({"action":action,"focused":focused,"popups":popups.into_iter().flatten().collect::<Vec<_>>(),"events":serde_json::from_str::<serde_json::Value>(text)?}),
    )
}
fn scenario() -> AutomationScenario {
    let style = env("SHADCN_STYLE", "nova");
    let mode = env("SHADCN_MODE", "light");
    let kind = kind();
    AutomationScenario::new("native-tooltips").step(
        "official hover/focus/press/provider transaction",
        move |ui| {
            let style = style.clone();
            let mode = mode.clone();
            async move {
                let source: Vec<serde_json::Value> = serde_json::from_str(include_str!(
                    "../tests/fixtures/tooltips-browser-transactions.json"
                ))?;
                let expected = source
                    .iter()
                    .find(|c| c["kind"] == kind && c["style"] == style && c["mode"] == mode)
                    .ok_or_else(|| anyhow::anyhow!("source Tooltip transaction missing"))?;
                let prefix = format!("artifacts/native-tooltip-input-{style}-{mode}-{kind}");
                let mut readings = Vec::new();
                ui.wait_for_id("a-trigger").visible().await?;
                ui.move_mouse((630.0, 830.0)).await?;
                for step in expected["steps"].as_array().unwrap() {
                    let action = step["action"].as_str().unwrap();
                    match action {
                        "initial" => {}
                        "hover-a" => ui.move_mouse((190.0, 160.0)).await?,
                        "escape" => ui.press_key(Key::Named(NamedKey::Escape)).await?,
                        "leave" => ui.move_mouse((630.0, 830.0)).await?,
                        "tab-a" | "tab-b" => ui.press_key(Key::Named(NamedKey::Tab)).await?,
                        "click-a" => ui.find_by_id("a-trigger").await?.click().await?,
                        "click-b" => ui.find_by_id("b-trigger").await?.click().await?,
                        "outside" => ui.find_by_id("outside").await?.click().await?,
                        "disable-a" => ui.find_by_id("disable").await?.click().await?,
                        "focus-disabled-a" => ui.find_by_id("a-trigger").await?.focus().await?,
                        _ => anyhow::bail!("unknown source action {action}"),
                    }
                    // Browser settle waits for presentation, not the provider's future grace timer.
                    // Global idle would consume that grace and change the compared interaction.
                    for name in ["a", "b"] {
                        let popup = format!("{name}-popup");
                        let visible = step["popups"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|id| id == &popup);
                        ui.wait_for_id(format!("phase-{name}"))
                            .value(if visible { "open" } else { "closed" })
                            .await?;
                    }
                    for _ in 0..3 {
                        ui.render_frame().await?;
                    }
                    let snapshot = ui.semantics_snapshot().await?;
                    readings.push(reading(action, &snapshot)?);
                    if action == "hover-a" && kind == "default" {
                        std::fs::write(
                            format!("{prefix}.json"),
                            serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                        )?;
                        ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
                    }
                }
                std::fs::write(
                    format!("{prefix}-state.json"),
                    serde_json::to_string_pretty(&readings)?,
                )?;
                for (actual, expected) in readings.iter().zip(expected["steps"].as_array().unwrap())
                {
                    anyhow::ensure!(
                        actual == expected,
                        "Tooltip mismatch at {}: actual={} expected={}",
                        actual["action"],
                        actual,
                        expected
                    );
                }
                Ok(())
            }
        },
    )
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native shadcn Tooltip".into(),
        width: 640,
        height: 840,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            if env("SHADCN_EDGE", "none") == "none" {
                scenario()
            } else {
                tooltip_edges::scenario(env("SHADCN_EDGE", "none"))
            },
        );
    }
    AppRunner::new(Demo { window }).run(())
}

#[path = "tooltips/edges.rs"]
mod tooltip_edges;
