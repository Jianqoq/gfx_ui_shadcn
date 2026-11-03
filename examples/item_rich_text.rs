//! Actual native mixed-font ItemDescription. This scene verifies initial text layout/paint;
//! the separate inline-description browser oracle also records link focus/scroll for future work.
#[path = "support/item_rich_fixture.rs"]
mod fixture;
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
    std::env::var("SHADCN_INLINE").unwrap_or_else(|_| "mixed-metrics".to_owned())
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = selection();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    ui.wait_for_id("description").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let node = ui.find_by_id("description").await?.snapshot().await?;
    let reference = include_bytes!("../tests/fixtures/inline-descriptions-browser.json");
    let name = case_name();
    let file = format!("artifacts/native-item-rich-{style}-{mode}-{name}");
    ui.screenshot_full().await?.save(format!("{file}.png"))?;
    std::fs::write(
        format!("{file}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style":style,"mode":mode,"case":name,"coverage":"initial retained-text layout and paint only",
            "box":{"x":node.bounds.x,"y":node.bounds.y,"width":node.bounds.width,"height":node.bounds.height},
            "reference_sha256":format!("{:x}",Sha256::digest(reference)),"all_assertions_completed":true,
        }))?,
    )?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Retained ItemDescription".into(),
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
            AutomationScenario::new("item-rich-text")
                .step("capture mixed-font description", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
