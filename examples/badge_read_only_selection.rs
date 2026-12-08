//! Exercise real Badge and Alert drag selection, with and without a document.
use anyhow::{Result, ensure};
use gfx_ui_shadcn::{
    alert::{Alert, AlertDescription, AlertProps, AlertState, AlertTitle},
    badge::{Badge, BadgeProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        clipboard,
        elements::{Rect, TextSelectionDocument},
        input::{Key, ModifiersState, MouseButton},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {badge alert { title description }})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    badge: Badge,
    #[child]
    alert: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> Result<()> {
        let (_, _, theme) = appearance();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .align_items(align_start())
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        self.badge.configure(
            &theme,
            BadgeProps {
                label: "Verified",
                ..Default::default()
            },
        )?;
        self.badge.label.automation_id("badge");
        self.alert.width(px(300.));
        self.alert
            .configure(&theme, &AlertState::default(), AlertProps::default())?;
        let scope = self.alert.context().clone();
        self.title.configure(ctx, &scope, "Account")?;
        self.title
            .text
            .width(Dimension::max_content())
            .automation_id("title");
        self.description.configure(ctx, &scope, "Changed")?;
        self.description
            .text
            .width(Dimension::max_content())
            .automation_id("description");
        if std::env::var_os("SHADCN_STANDALONE_TEXT").is_none() {
            TextSelectionDocument::new(ctx, self.root.as_ref())?;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

struct ClipboardRestore(String);
impl Drop for ClipboardRestore {
    fn drop(&mut self) {
        let _ = clipboard::set_text(self.0.as_str());
    }
}

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (style, mode, theme)
}

async fn copied(ui: &UiAutomation, start: &str, end: &str) -> Result<String> {
    let center = |b: gfx_ui_shadcn::gfx_ui::semantics::AutomationBounds| {
        (b.x + b.width * 0.5, b.y + b.height * 0.5)
    };
    let start = ui.find_by_id(start).await?.snapshot().await?.bounds;
    let end = ui.find_by_id(end).await?.snapshot().await?.bounds;
    ui.drag(center(start), center(end), 16).await?;
    clipboard::set_text("selection-boundary-untouched")?;
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    let copy = ui.press_key(Key::Character("c".into())).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    copy?;
    ui.render_frame().await?;
    Ok(clipboard::get_text()?.replace("\r\n", "\n"))
}

async fn run(ui: UiAutomation) -> Result<()> {
    let _restore = ClipboardRestore(clipboard::get_text()?);
    let (style, mode, _) = appearance();
    ui.wait_for_id("badge").visible().await?;
    if std::env::var_os("SHADCN_STANDALONE_TEXT").is_some() {
        let actual = copied(&ui, "title", "description").await?;
        ensure!(actual == "ount", "Standalone copy changed: {actual:?}");
        return Ok(());
    }

    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../tests/fixtures/badge-alert-selection-browser.json"
    ))?;
    let reports = source["reports"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing source reports"))?;
    let expected = reports
        .iter()
        .find(|report| report["style"] == style && report["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing source report for {style}/{mode}"))?;
    for (start, end) in [
        ("badge", "title"),
        ("title", "badge"),
        ("title", "description"),
        ("badge", "description"),
    ] {
        // Release the previous range before initiating the reverse or extended gesture.
        ui.click((5., 5.), MouseButton::Left).await?;
        let actual = copied(&ui, start, end).await?;
        let expected = expected[format!("{start}-{end}")]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing source result for {start} to {end}"))?;
        ensure!(
            actual == expected,
            "{start} to {end}: native {actual:?}, Chromium {expected:?}"
        );
    }
    println!("Matched native document text across Badge and Alert for {style}/{mode}.");
    Ok(())
}

fn main() -> Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Badge and Alert selection".into(),
        width: 480,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("badge-read-only-handoff").step("Native range", run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
