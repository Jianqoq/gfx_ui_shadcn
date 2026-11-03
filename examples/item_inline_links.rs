//! Actual native inline links, pointer hover and keyboard activation in ItemDescription.
#[path = "support/item_inline_fixture.rs"]
mod fixture;
#[path = "support/item_inline_focus.rs"]
mod modality;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: fixture::Page,
}
fn selection() -> (Style, Mode) {
    (
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        },
        if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        },
    )
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = selection();
        fixture::configure_case(&mut self.root, ctx, &Theme::new(mode, style), &case_name())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn case_name() -> String {
    std::env::var("SHADCN_INLINE").unwrap_or_else(|_| "links".to_owned())
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_FOCUS_ACTION").is_some() {
        return modality::capture(ui).await;
    }
    let (style, mode) = selection();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    ui.wait_for_id("description").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let node = ui.find_by_id("description").await?.snapshot().await?;
    let reference = include_bytes!("../tests/fixtures/inline-descriptions-browser.json");
    let name = case_name();
    let file = if let Some(viewport) = fixture::outline_viewport() {
        format!(
            "artifacts/native-item-outline-{style}-{mode}-{name}-{viewport}-scale{}",
            fixture::outline_scale()?
        )
    } else {
        format!("artifacts/native-item-inline-{style}-{mode}-{name}")
    };
    ui.screenshot_full().await?.save(format!("{file}.png"))?;
    let links = ui
        .find_all_by_role(gfx_ui::semantics::SemanticRole::Link)
        .await?;
    let mut anchors = Vec::new();
    for link in &links {
        let node = link.snapshot().await?;
        anchors.push(serde_json::json!({"name":node.name,"href":node.url,"box":{"x":node.bounds.x,"y":node.bounds.y,"width":node.bounds.width,"height":node.bounds.height}}));
    }
    let mut activated = false;
    let mut focus_phases = Vec::new();
    if let Some(link) = links.first() {
        let bounds = link.snapshot().await?.bounds;
        ui.move_mouse((
            bounds.x + bounds.width * 0.5,
            bounds.y + (bounds.height * 0.5).min(10.),
        ))
        .await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.screenshot_full()
            .await?
            .save(format!("{file}-hover.png"))?;
        ui.move_mouse((740., 520.)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Tab))
            .await?;
        anyhow::ensure!(
            link.is_focused().await?,
            "First Tab must skip source text and focus the first anchor"
        );
        ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Space))
            .await?;
        anyhow::ensure!(
            ui.find_by_id("count")
                .await?
                .snapshot()
                .await?
                .name
                .as_deref()
                == Some("0"),
            "Space must not navigate inline links"
        );
        ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Enter))
            .await?;
        anyhow::ensure!(
            ui.find_by_id("count")
                .await?
                .snapshot()
                .await?
                .name
                .as_deref()
                == Some("1"),
            "Enter must invoke the host route"
        );
        activated = true;
        ui.screenshot_full()
            .await?
            .save(format!("{file}-focused.png"))?;
    }
    for (index, target) in links.iter().enumerate() {
        if index > 0 {
            ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Tab))
                .await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        anyhow::ensure!(
            target.is_focused().await?,
            "Tab must focus the next native anchor"
        );
        let mut phase_anchors = Vec::new();
        for link in &links {
            let node = link.snapshot().await?;
            phase_anchors.push(serde_json::json!({"name":node.name,"href":node.url,"box":{"x":node.bounds.x,"y":node.bounds.y,"width":node.bounds.width,"height":node.bounds.height}}));
        }
        let scroll = anchors[0]["box"]["y"].as_f64().unwrap()
            - phase_anchors[0]["box"]["y"].as_f64().unwrap();
        focus_phases.push(serde_json::json!({"op":format!("tab{index}"),"scroll":scroll,"focused_href":target.snapshot().await?.url,"anchors":phase_anchors}));
        ui.screenshot_full()
            .await?
            .save(format!("{file}-tab{index}.png"))?;
    }
    std::fs::write(
        format!("{file}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style":style,"mode":mode,"case":name,"viewport":fixture::outline_viewport(),"authored_scale":fixture::outline_scale()?,"case_sha256":format!("{:x}",Sha256::digest(include_bytes!("../tests/fixtures/inline-description-cases.json"))),"coverage":"native initial/hover boxes, Enter/Space activation and actual focus scrolling through all anchors",
            "box":{"x":node.bounds.x,"y":node.bounds.y,"width":node.bounds.width,"height":node.bounds.height},
            "anchors":anchors,"keyboard_activation":activated,"focus_phases":focus_phases,
            "reference_sha256":format!("{:x}",Sha256::digest(reference)),"all_assertions_completed":true,
        }))?,
    )?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Inline ItemDescription".into(),
        width: 760,
        height: 540,
        default_font: Some(FONT_FAMILY),
        pixel_align: true,
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("item-inline-links")
                .step("capture inline description", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
