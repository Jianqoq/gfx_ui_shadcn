//! Real DX12 Badge acceptance with pointer, keyboard and caller-owned render targets.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/badge_fixture.rs"]
mod fixture;

use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
        input::{Key, NamedKey},
        macros::{app, component},
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}
impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, style, _, mode) = appearance();
        let theme = Theme::new(mode, style);
        fixture::populate(
            &mut self.root,
            ctx,
            &theme,
            &fixture::SceneState::new(&theme),
        )
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn snapshot_to(ui: &UiAutomation, path: &str) -> anyhow::Result<AutomationSnapshot> {
    let scene = ui.semantics_snapshot().await?;
    std::fs::write(
        path,
        serde_json::to_string_pretty(&capture::metrics(&scene))?,
    )?;
    Ok(scene)
}

async fn run(ui: &UiAutomation, style: &str, mode: &str) -> anyhow::Result<()> {
    let stem = format!("artifacts/native-badges-{style}-{mode}");
    ui.wait_for_id("custom").visible().await?;
    ui.move_mouse((840.0, 340.0)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let initial = snapshot_to(ui, &format!("{stem}.json")).await?;
    ui.screenshot_full().await?.save(format!("{stem}.png"))?;
    let links = ui.find_all_by_role(SemanticRole::Link).await?;
    anyhow::ensure!(links.len() == 6);
    for id in ["span-default", "placeholder"] {
        let node = initial.unique_node_by_automation_id(id).unwrap();
        anyhow::ensure!(!node.focusable && !node.invokable);
    }

    for id in ["span-ghost", "link-default", "span-link", "decoration"] {
        let node = initial.unique_node_by_automation_id(id).unwrap();
        let bounds = node.bounds;
        ui.move_mouse((
            bounds.x + bounds.width * 0.5,
            bounds.y + bounds.height * 0.5,
        ))
        .await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.screenshot_full()
            .await?
            .save(format!("{stem}-{id}-hover.png"))?;
    }
    ui.move_mouse((840.0, 340.0)).await?;
    let mut keyboard = Vec::new();
    for id in [
        "link-default",
        "link-secondary",
        "link-destructive",
        "link-outline",
        "link-ghost",
        "link-link",
        "invalid",
        "custom",
    ] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        let owner = ui.find_by_id(id).await?;
        anyhow::ensure!(owner.is_focused().await?, "Tab did not reach {id}");
        keyboard.push(id);
        if id == "link-outline" {
            ui.press_key(Key::Named(NamedKey::Space)).await?;
            anyhow::ensure!(count(ui).await? == 0);
            ui.press_key(Key::Named(NamedKey::Enter)).await?;
            anyhow::ensure!(count(ui).await? == 1);
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            ui.screenshot_full()
                .await?
                .save(format!("{stem}-focus.png"))?;
        }
    }
    let old = initial.unique_node_by_automation_id("live").unwrap();
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let mut in_flight_width = None;
    let target = ui.find_by_id("live").await?;
    for _ in 0..12 {
        ui.render_frame().await?;
        let width = target.snapshot().await?.bounds.width;
        if width > old.bounds.width && width < old.bounds.width + 2.0 {
            in_flight_width = Some(width);
            break;
        }
    }
    anyhow::ensure!(
        in_flight_width.is_some(),
        "Badge skipped its live padding transition"
    );
    anyhow::ensure!(count(ui).await? == 2);
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let live = snapshot_to(ui, &format!("{stem}-live.json")).await?;
    ui.screenshot_full()
        .await?
        .save(format!("{stem}-live.png"))?;
    let new = live.unique_node_by_automation_id("live").unwrap();
    anyhow::ensure!(new.id == old.id && (new.bounds.width - old.bounds.width - 2.0).abs() < 0.03);
    std::fs::write(
        format!("{stem}-interaction.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "tab": keyboard, "activations": count(ui).await?, "sameLiveOwner": new.id == old.id,
            "transitionWidth": in_flight_width,
        }))?,
    )?;
    Ok(())
}

async fn count(ui: &UiAutomation) -> anyhow::Result<u32> {
    let count = ui.find_by_id("badge-scene").await?.snapshot().await?.value;
    match count {
        Some(AutomationValue::Number(value)) => Ok(value as u32),
        _ => anyhow::bail!("Missing Badge host activation log"),
    }
}

fn appearance() -> (&'static str, Style, &'static str, Mode) {
    let vega = std::env::var("SHADCN_STYLE").as_deref() == Ok("vega");
    let dark = std::env::var("SHADCN_MODE").as_deref() == Ok("dark");
    let (style_name, style) = if vega {
        ("vega", Style::Vega)
    } else {
        ("nova", Style::Nova)
    };
    let (mode_name, mode) = if dark {
        ("dark", Mode::Dark)
    } else {
        ("light", Mode::Light)
    };
    (style_name, style, mode_name, mode)
}

fn main() -> anyhow::Result<()> {
    let (style_name, _, mode_name, _) = appearance();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Badge".into(),
        width: 860,
        height: 360,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-badges").step(
                "native Badge geometry, hover and render-host activation",
                move |ui| async move { run(&ui, style_name, mode_name).await },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
