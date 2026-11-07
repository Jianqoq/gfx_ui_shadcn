//! Real Alert typography, paragraphs and inline link interaction against the pinned browser scene.
use gfx_ui_shadcn::{
    alert::{Alert, AlertDescription, AlertProps, AlertState, AlertTitle, AlertVariant},
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::{AlignSelf, Display},
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        var::State,
    },
    prose::{
        InlineContent, InlineLink, InlineNode, InlineText, Paragraph, TextLinkEvents, TextNode,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};

#[component(hierarchy:root {notice {title {heading} direct {first last literal} group {nested}} toggle route})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    notice: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    heading: InlineText,
    #[child]
    direct: AlertDescription,
    #[child]
    first: Paragraph<InlineText>,
    #[child]
    last: Paragraph,
    #[child]
    literal: TextNode,
    #[child]
    group: Rect,
    #[child]
    nested: AlertDescription,
    #[child]
    toggle: Button,
    #[child]
    route: Text,
}

fn mode_style() -> (Mode, Style) {
    (
        if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        },
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        },
    )
}

fn grouped_link(id: &str, href: &str, text: &str) -> InlineNode {
    InlineNode::Group(vec![InlineNode::Link(InlineLink {
        id: id.to_owned(),
        href: Some(href.to_owned()),
        accessible_name: None,
        children: vec![InlineNode::text(text)],
    })])
}

impl WidgetInit for Page {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style) = mode_style();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;

        let state = AlertState::default();
        state.variant.set(AlertVariant::Destructive);
        self.notice
            .configure(&theme, &state, AlertProps::default())?;
        let scope = self.notice.context().clone();
        self.title.configure(ctx, &scope, "")?;
        self.direct.configure(ctx, &scope, "")?;
        self.group.display(Display::Block);
        self.nested.configure(ctx, &scope, "Archive available.")?;
        self.last.content.text("Data files are local.".to_owned());
        self.literal.set_text(" ")?;

        self.notice.automation_id("rich-alert");
        self.title.automation_id("rich-title");
        self.direct.automation_id("rich-direct");
        self.first.automation_id("rich-first");
        self.last.automation_id("rich-last");
        self.nested.automation_id("rich-nested");

        let route = State::new("Ready".to_owned());
        let output = route.clone();
        let events = TextLinkEvents::new(move |destination, _| {
            output.set(destination.to_owned());
            Ok(())
        });
        self.heading.configure(
            ctx,
            &theme,
            None,
            InlineContent::new([
                InlineNode::text("Data source "),
                grouped_link("title-link", "#settings", "settings"),
            ])?,
            events.clone(),
        )?;
        self.first.content.configure(
            ctx,
            &theme,
            None,
            InlineContent::new([
                InlineNode::text("Read "),
                grouped_link("description-link", "#guide", "the guide"),
                InlineNode::text(" first."),
            ])?,
            events,
        )?;
        self.route
            .text(&route)
            .accessible_name(&route)
            .automation_id("rich-route")
            .font_size(14.0)
            .line_height(20.0)
            .semantic_role(SemanticRole::Status);

        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle variant",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                state
                    .variant
                    .set(if state.variant.get_val() == AlertVariant::Destructive {
                        AlertVariant::Default
                    } else {
                        AlertVariant::Destructive
                    });
                Ok(())
            }),
        )?;
        self.toggle
            .align_self(Some(AlignSelf::START))
            .automation_id("rich-toggle");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}

async fn boxes(ui: &UiAutomation) -> anyhow::Result<BTreeMap<String, Value>> {
    let snapshot = ui.semantics_snapshot().await?;
    let mut result = BTreeMap::new();
    for (id, link_name) in [
        ("rich-alert", None),
        ("rich-title", None),
        ("rich-direct", None),
        ("rich-first", None),
        ("rich-last", None),
        ("rich-nested", None),
        ("title-link", Some("settings")),
        ("description-link", Some("the guide")),
    ] {
        let node = if let Some(name) = link_name {
            snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Link && node.name.as_deref() == Some(name))
                .ok_or_else(|| anyhow::anyhow!("missing link {name}"))?
        } else {
            snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("missing unique automation node {id}"))?
        };
        let b = node.bounds;
        result.insert(
            id.to_owned(),
            json!({
                "box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},
                "href":node.url,
                "focusable":node.focusable,
                "invokable":node.invokable,
            }),
        );
    }
    Ok(result)
}

async fn route(ui: &UiAutomation) -> anyhow::Result<Option<String>> {
    Ok(ui.find_by_id("rich-route").await?.snapshot().await?.name)
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (mode, style) = mode_style();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let base = format!("artifacts/native-alert-prose-{style}-{mode}");
    let timeout = Duration::from_secs(3);

    ui.wait_for_id("rich-first").visible().await?;
    ui.move_mouse((500.0, 280.0)).await?;
    ui.wait_until_idle(timeout).await?;
    let idle = boxes(&ui).await?;
    ui.screenshot_full().await?.save(format!("{base}.png"))?;

    let description = ui.find_by_name("the guide").await?;
    let anchor = description.snapshot().await?;
    let b = anchor.bounds;
    ui.move_mouse((b.x + b.width * 0.5, b.y + b.height * 0.5))
        .await?;
    ui.wait_until_idle(timeout).await?;
    let hover = boxes(&ui).await?;
    assert_eq!(hover, idle);
    ui.screenshot_full()
        .await?
        .save(format!("{base}-hover.png"))?;

    ui.move_mouse((500.0, 280.0)).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    let title = ui.find_by_name("settings").await?;
    assert!(title.is_focused().await?);
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    assert_eq!(route(&ui).await?.as_deref(), Some("Ready"));
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    assert_eq!(route(&ui).await?.as_deref(), Some("#settings"));
    description.click().await?;
    assert_eq!(route(&ui).await?.as_deref(), Some("#guide"));
    ui.find_by_id("rich-toggle").await?.click().await?;
    ui.move_mouse((500.0, 280.0)).await?;
    ui.wait_until_idle(timeout).await?;
    let normal = boxes(&ui).await?;
    assert_eq!(normal, idle);
    assert_eq!(description.snapshot().await?.id, anchor.id);
    std::fs::write(
        format!("{base}.json"),
        serde_json::to_vec_pretty(&json!({ "idle":idle, "hover":hover, "normal":normal }))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Alert prose".into(),
        width: 520,
        height: 300,
        pixel_align: true,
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
            AutomationScenario::new("native-alert-prose")
                .step("Alert typography and link interaction", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
