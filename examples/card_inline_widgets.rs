#[path = "support/card_inline_widgets.rs"]
mod fixture;

use anyhow::{Context, ensure};
use fixture::InlineCard;
use gfx_ui_shadcn::{
    gfx_ui::{
        Brush,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::app,
        prelude::{align_start, pct},
        semantics::{AutomationNode, AutomationSnapshot},
    },
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

#[derive(Clone)]
pub struct Options {
    style: Style,
    mode: Mode,
    direction: LayoutDirection,
    links: bool,
    name: String,
}

impl Options {
    fn from_env() -> Self {
        let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".to_owned());
        let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned());
        let direction = std::env::var("SHADCN_DIRECTION").unwrap_or_else(|_| "ltr".to_owned());
        let links = std::env::var_os("SHADCN_INLINE_LINKS").is_some();
        let suffix = if links { "-links" } else { "" };
        Self {
            style: if style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
            mode: if mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            direction: if direction == "rtl" {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            },
            links,
            name: format!("{style}-{mode}-{direction}{suffix}"),
        }
    }
}

impl WidgetInit for InlineCard {
    type Args<'a> = Options;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, options: Options) -> anyhow::Result<()> {
        let theme = Theme::new(options.mode, options.style);
        self.configure(ctx, &theme, options.direction, options.links)?;
        self.root
            .root
            .height(pct(100.))
            .align_items(align_start())
            .color(Brush::Solid(theme.tokens.get_val().background));
        Ok(())
    }
}

fn node<'a>(snapshot: &'a AutomationSnapshot, id: &'a str) -> anyhow::Result<&'a AutomationNode> {
    snapshot
        .unique_node_by_automation_id(id)
        .with_context(|| format!("native node {id}"))
}

fn measure(snapshot: &AutomationSnapshot) -> anyhow::Result<Value> {
    let entries = ["card", "title", "description", "badge", "apply"].into_iter().map(|id| {
        let bounds = node(snapshot, id)?.bounds;
        Ok((id.to_owned(), json!({ "x": bounds.x, "y": bounds.y, "width": bounds.width, "height": bounds.height })))
    }).collect::<anyhow::Result<serde_json::Map<String, Value>>>()?;
    Ok(Value::Object(entries))
}

async fn compare(ui: UiAutomation, options: Options) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let folder = Path::new("artifacts/card-atomic-inline");
    std::fs::create_dir_all(folder)?;

    if options.links {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        let first = ui.semantics_snapshot().await?;
        ensure!(
            first
                .nodes
                .iter()
                .any(|node| node.focused && node.url.as_deref() == Some("#before"))
        );
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("apply").focused(true).await?;
    let wide = ui.semantics_snapshot().await?;
    let action = node(&wide, "apply")?.id;

    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("counter").value("1").await?;

    let mut results = Vec::new();
    for width in [260, 172, 122] {
        ui.resize_logical(width + 48, 280).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let current = ui.semantics_snapshot().await?;
        let control = node(&current, "apply")?;
        ensure!(
            control.id == action && control.focused && control.visible,
            "focus changed at width {width}"
        );
        ensure!(control.bounds.width > 30. && control.bounds.height > 0.);
        results.push(json!({ "width": width, "measurements": measure(&current)? }));
        ui.screenshot_full()
            .await?
            .save(folder.join(format!("native-{}-{width}.png", options.name)))?;
    }

    ui.find_by_id("apply").await?.click().await?;
    ui.wait_for_id("counter").value("2").await?;
    if options.links {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        let last = ui.semantics_snapshot().await?;
        ensure!(
            last.nodes
                .iter()
                .any(|node| node.focused && node.url.as_deref() == Some("#after"))
        );
    }

    std::fs::write(
        folder.join(format!("native-{}.json", options.name)),
        serde_json::to_string_pretty(&results)?,
    )?;
    println!("Card native inline widgets: {}", options.name);
    Ok(())
}

#[app(hierarchy:window,args:Options)]
struct Demo {
    window: Window<InlineCard>,
}

fn main() -> anyhow::Result<()> {
    let options = Options::from_env();
    let scenario = AutomationScenario::new("card-inline-widgets").step(
        "Resize an actual Card with retained inline widgets",
        {
            let options = options.clone();
            move |ui| compare(ui, options.clone())
        },
    );
    let window = Window::new(WindowConfig {
        title: "Card inline widgets".into(),
        width: 308,
        height: 280,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(1, scenario);
    AppRunner::new(Demo { window }).run(options)
}
