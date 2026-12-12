//! Native text-link acceptance inside actual Accordion Content, matching reference/prose-links.tsx.
use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionContent, AccordionContentProps, AccordionEvents, AccordionItem,
        AccordionItemEvents, AccordionItemProps, AccordionState, AccordionTrigger,
        AccordionTriggerProps,
    },
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    prose::{ProseContext, TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use std::time::Duration;
#[component(hierarchy:root {trigger panel})]
struct Disclosure {
    #[child]
    root: Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    panel: AccordionContent,
}
#[component(hierarchy:root {doc placeholder next glyphs toggle status},prepare:prepare)]
struct Body {
    #[child]
    root: Rect,
    #[child]
    doc: TextLink,
    #[child]
    placeholder: TextLink,
    #[child]
    next: TextLink,
    #[child]
    glyphs: TextLink,
    #[child]
    toggle: Button,
    #[child]
    status: Text,
    #[default(StateCell::new(true))]
    active: StateCell<bool>,
    #[default(StateCell::new(0u32))]
    count: StateCell<u32>,
    #[default(State::new("Ready".to_owned()))]
    log: State<String>,
    #[default(None)]
    theme: Option<Theme>,
    #[default(None)]
    prose: Option<ProseContext>,
    #[default(None)]
    prepared: Option<bool>,
}
impl Body {
    fn navigation(&self) -> TextLinkEvents {
        let count = self.count.clone();
        let log = self.log.clone();
        TextLinkEvents::new(move |href, _| {
            let n = count.get_val() + 1;
            count.set(n);
            log.set(format!("{href} · {n}"));
            Ok(())
        })
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prose: &ProseContext,
        prefix: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.0));
        ctx.provide_text_style(
            self.id(),
            theme.tokens.map_state(|t| TextStyle {
                color: Some(gfx_ui::Brush::Solid(t.muted_foreground)),
                ..Default::default()
            }),
        )?;
        self.doc.root.automation_id(format!("{prefix}-doc"));
        let veto = StateCell::new(false);
        let cancel = veto.clone();
        ctx.register_command(
            self.id(),
            &Command::new(
                format!("{prefix}-veto"),
                "Cancel next navigation",
                move |_| {
                    cancel.set(true);
                    Ok(())
                },
            ),
        )?;
        self.doc.on_activated(ctx, move |event| {
            if veto.get_val() {
                veto.set(false);
                event.prevent_default();
            } else {
                event.prevent_component_action();
            }
            Ok(())
        });
        self.placeholder
            .root
            .automation_id(format!("{prefix}-placeholder"));
        self.next.root.automation_id(format!("{prefix}-next"));
        self.placeholder.configure(
            ctx,
            theme,
            Some(prose),
            TextLinkProps {
                label: "Placeholder anchor",
                ..Default::default()
            },
            TextLinkEvents::default(),
        )?;
        let events = self.navigation();
        self.next.configure(
            ctx,
            theme,
            Some(prose),
            TextLinkProps {
                label: "Next destination",
                href: Some("../next"),
                ..Default::default()
            },
            events,
        )?;
        self.glyphs.root.automation_id(format!("{prefix}-glyphs"));
        let events = self.navigation();
        self.glyphs.configure(
            ctx,
            theme,
            Some(prose),
            TextLinkProps {
                label: "Typography & glyphs",
                href: Some("#glyphs"),
                ..Default::default()
            },
            events,
        )?;
        let active = self.active.clone();
        self.toggle.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Toggle destination",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                active.set(!active.get_val());
                Ok(())
            }),
        )?;
        self.toggle.root.automation_id(format!("{prefix}-toggle"));
        self.status
            .text(&self.log)
            .semantic_role(gfx_ui::semantics::SemanticRole::Status)
            .accessible_name(&self.log)
            .font_size(12.0)
            .line_height(20.0)
            .automation_id(format!("{prefix}-status"));
        self.theme = Some(theme.clone());
        self.prose = Some(prose.clone());
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let active = self.active.get_val();
        if self.prepared == Some(active) {
            return Ok(());
        }
        let events = if active {
            self.navigation()
        } else {
            TextLinkEvents::default()
        };
        self.doc.configure(
            ctx,
            self.theme.as_ref().expect("configured body"),
            self.prose.as_ref(),
            TextLinkProps {
                label: "Read documentation",
                href: active.then_some("#docs"),
                ..Default::default()
            },
            events,
        )?;
        self.prepared = Some(active);
        Ok(())
    }
}
#[component(hierarchy:root {heading accordion {item}})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    accordion: Accordion,
    #[child]
    item: AccordionItem<Disclosure>,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        style: Style,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        theme.style.set(style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Native text links".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM);
        let value = State::new(vec!["links".to_owned()]);
        let output = value.clone();
        self.accordion.configure(
            ctx,
            &AccordionState::controlled(value),
            AccordionEvents::new(move |next, _| {
                output.set(next.to_vec());
                Ok(())
            }),
        )?;
        self.item.configure(
            ctx,
            &theme,
            &self.accordion.context(),
            AccordionItemProps {
                value: Some("links"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )?;
        self.item
            .content
            .root
            .display(gfx_ui::lib::taffy::Display::Block);
        self.item.content.trigger.configure(
            ctx,
            &theme,
            &self.item.context(),
            AccordionTriggerProps {
                label: "Inherited link styles",
                ..Default::default()
            },
        )?;
        self.item
            .content
            .trigger
            .button_mut()
            .automation_id(format!("{prefix}-trigger"));
        let prose = self.item.content.panel.context().prose()?;
        let prefix = prefix.to_owned();
        let body_theme = theme.clone();
        self.item.content.panel.configure::<Body, _>(
            ctx,
            &theme,
            &self.item.context(),
            AccordionContentProps::default(),
            move |body, ctx| body.configure(ctx, &body_theme, &prose, &prefix),
        )?;
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        self.light.configure(ctx, Mode::Light, style, "light")?;
        self.dark.configure(ctx, Mode::Dark, style, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn metrics(snapshot: &gfx_ui::semantics::AutomationSnapshot) -> Vec<serde_json::Value> {
    snapshot.nodes.iter().filter_map(|n|n.automation_id.as_ref().map(|id|{let b=n.bounds;serde_json::json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},"href":n.url,"focusable":n.focusable,"invokable":n.invokable,"name":n.name})})).collect()
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native prose links".into(),
        width: 920,
        height: 640,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            "vega"
        } else {
            "nova"
        };
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-prose-links").step(
                "source descendant styles, native navigation and fresh body lifetime",
                move |ui| async move {
                    ui.wait_for_id("light-doc").visible().await?;
                    ui.move_mouse((910.0, 630.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let doc = snapshot.unique_node_by_automation_id("light-doc").unwrap();
                    let original = doc.id;
                    let point = doc.bounds.center().unwrap();
                    std::fs::write(
                        format!("artifacts/native-prose-links-{style}.json"),
                        serde_json::to_string_pretty(&metrics(&snapshot))?,
                    )?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-prose-links-{style}.png"))?;
                    ui.move_mouse(point).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-prose-links-{style}-hover.png"))?;
                    let placeholder_point = snapshot
                        .unique_node_by_automation_id("light-placeholder")
                        .unwrap()
                        .bounds
                        .center()
                        .unwrap();
                    ui.move_mouse(placeholder_point).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full().await?.save(format!(
                        "artifacts/native-prose-links-{style}-placeholder-hover.png"
                    ))?;
                    ui.move_mouse((910.0, 630.0)).await?;
                    ui.find_by_id("light-doc").await?.focus().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-prose-links-{style}-focus.png"))?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    assert_eq!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-status")
                            .unwrap()
                            .name
                            .as_deref(),
                        Some("Ready")
                    );
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    assert_eq!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-status")
                            .unwrap()
                            .name
                            .as_deref(),
                        Some("#docs · 1")
                    );
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-next").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    assert_eq!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-status")
                            .unwrap()
                            .name
                            .as_deref(),
                        Some("../next · 2")
                    );
                    ui.invoke_command("light-veto").await?;
                    ui.find_by_id("light-toggle").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let placeholder = snapshot.unique_node_by_automation_id("light-doc").unwrap();
                    assert_eq!(placeholder.id, original);
                    assert!(
                        placeholder.url.is_none()
                            && !placeholder.invokable
                            && !placeholder.focusable
                    );
                    ui.find_by_id("light-trigger").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-next").focused(true).await?;
                    ui.find_by_id("light-toggle").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    assert_eq!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-doc")
                            .unwrap()
                            .id,
                        original
                    );
                    ui.find_by_id("light-doc").await?.focus().await?;
                    for expected in ["../next · 2", "#docs · 3"] {
                        ui.press_key(Key::Named(NamedKey::Enter)).await?;
                        ui.wait_until_idle(Duration::from_secs(2)).await?;
                        assert_eq!(
                            ui.find_by_id("light-status")
                                .await?
                                .snapshot()
                                .await?
                                .name
                                .as_deref(),
                            Some(expected)
                        );
                    }
                    ui.find_by_id("light-trigger").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    assert!(
                        ui.semantics_snapshot()
                            .await?
                            .unique_node_by_automation_id("light-doc")
                            .is_none()
                    );
                    ui.find_by_id("light-trigger").await?.click().await?;
                    ui.wait_for_id("light-doc").visible().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    assert_ne!(
                        snapshot
                            .unique_node_by_automation_id("light-doc")
                            .unwrap()
                            .id,
                        original
                    );
                    assert_eq!(
                        snapshot
                            .unique_node_by_automation_id("light-status")
                            .unwrap()
                            .name
                            .as_deref(),
                        Some("Ready")
                    );
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
