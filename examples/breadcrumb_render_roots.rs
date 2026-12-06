//! Native paint and keyboard comparison for BreadcrumbLink's actual authored render root.
use gfx_ui_shadcn::{
    breadcrumb::{
        Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbLinkRenderProps, BreadcrumbList,
    },
    data::SourceElement,
    gfx_ui::{
        self, Brush, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, SvgDocument, Text},
        input::{Key, MouseButton, NamedKey},
        interaction::ActivationKeys,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        text::TextStyle,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::time::Duration;

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12"><rect width="12" height="12" fill="currentColor"/></svg>"#;
const PROBES: [(&str, (f32, f32)); 3] = [
    ("anchor", (36.0, 36.0)),
    ("button", (66.0, 36.0)),
    ("span", (96.0, 36.0)),
];

#[component(hierarchy:root {icon})]
struct RenderRoot {
    #[child]
    root: Rect,
    #[child]
    icon: Svg,
}
impl RenderRoot {
    fn configure(&mut self, ctx: &mut BuildContext, name: &str) -> gfx_ui::errors::Result<()> {
        self.root
            .width(px(24.0))
            .height(px(24.0))
            .align_items(align_center())
            .justify_content(justify_center())
            .automation_id(name);
        self.icon
            .width(px(12.0))
            .height(px(12.0))
            .document(SvgDocument::parse(ICON, Color::BLACK)?)
            .exclude_from_semantics()
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.icon.inherit_current_color(ctx)?;
        Ok(())
    }

    fn activate(
        &mut self,
        ctx: &mut BuildContext,
        role: SemanticRole,
        keys: ActivationKeys,
        name: &str,
        counter: &StateCell<u32>,
    ) {
        self.root.semantic_role(role).accessible_name(name);
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_activation_keys(keys);
        let counter = counter.clone();
        self.root.on_activated(ctx, move |_| {
            counter.set(counter.get_val() + 1);
            Ok(())
        });
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
enum Phase {
    #[default]
    Initial,
    Disabled,
    Restored,
}

#[component(hierarchy:root {trail {list {first {anchor} middle {button} last {span}}} status phase_control}, initialize:initialize, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    trail: Breadcrumb,
    #[child]
    list: BreadcrumbList,
    #[child]
    first: BreadcrumbItem,
    #[child]
    anchor: BreadcrumbLink<RenderRoot>,
    #[child]
    middle: BreadcrumbItem,
    #[child]
    button: BreadcrumbLink<RenderRoot>,
    #[child]
    last: BreadcrumbItem,
    #[child]
    span: BreadcrumbLink<RenderRoot>,
    #[child]
    status: Text,
    #[child]
    phase_control: Rect,
    #[default(StateCell::new(0))]
    initial_actions: StateCell<u32>,
    #[default(StateCell::new(0))]
    replacement_actions: StateCell<u32>,
    #[default(StateCell::new(Phase::Initial))]
    phase: StateCell<Phase>,
    #[default(Phase::Initial)]
    applied: Phase,
}

impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let (style, mode) = profile_names();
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
        let anchor = StateCell::new(0);
        let button = self.initial_actions.clone();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(24.0))
            .color(theme.tokens.get_val().background);
        self.trail.configure(Some("Location"));
        self.list.configure(ctx, &theme)?;
        ctx.provide_text_style(
            self.list.id(),
            TextStyle {
                color: Some(Brush::Solid(Color::rgb(180, 35, 24))),
                ..Default::default()
            },
        )?;
        for item in [&mut self.first, &mut self.middle, &mut self.last] {
            item.configure(&theme);
        }

        for (part, (name, _), element) in [
            (&mut self.anchor, PROBES[0], SourceElement::Link),
            (&mut self.button, PROBES[1], SourceElement::Button),
            (&mut self.span, PROBES[2], SourceElement::Other),
        ] {
            part.root.configure(ctx, name)?;
            match element {
                SourceElement::Link => {
                    part.root.activate(
                        ctx,
                        SemanticRole::Link,
                        ActivationKeys::Enter,
                        "Open link",
                        &anchor,
                    );
                    part.root.root.semantic_url("#destination");
                }
                SourceElement::Button => {
                    part.root.activate(
                        ctx,
                        SemanticRole::Button,
                        ActivationKeys::EnterAndSpace,
                        "Open button",
                        &button,
                    );
                }
                SourceElement::Other | SourceElement::Image => {}
            }
            part.configure_render(
                ctx,
                &theme,
                BreadcrumbLinkRenderProps {
                    element: Some(element),
                    ..Default::default()
                },
            )?;
        }
        self.status.automation_id("status").text(" ".to_owned());
        self.status.semantic_value(SemanticValue::computed(move || {
            AutomationValue::Text(format!("{},{}", anchor.get_val(), button.get_val()))
        }));
        self.phase_control
            .position(absolute())
            .inset_left(px(216.0))
            .inset_top(px(65.0))
            .width(px(24.0))
            .height(px(24.0))
            .semantic_role(SemanticRole::Button)
            .accessible_name("Change button phase")
            .automation_id("phase");
        self.phase_control.activation_keys(ActivationKeys::Enter);
        let phase = self.phase.clone();
        self.phase_control.on_activated(ctx, move |_| {
            phase.set(match phase.get_val() {
                Phase::Initial => Phase::Disabled,
                Phase::Disabled | Phase::Restored => Phase::Restored,
            });
            Ok(())
        });
        let (phase, actions) = (self.phase.clone(), self.replacement_actions.clone());
        self.phase_control
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(format!("{:?},{}", phase.get_val(), actions.get_val()))
            }));
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let phase = self.phase.get_val();
        if phase != self.applied {
            self.applied = phase;
            let root = self.button.root.as_mut();
            root.drop_events(ctx)?;
            let actions = if phase == Phase::Restored {
                &self.replacement_actions
            } else {
                &self.initial_actions
            };
            root.activate(
                ctx,
                SemanticRole::Button,
                ActivationKeys::EnterAndSpace,
                "Open button",
                actions,
            );
            root.interaction_handle()
                .set_enabled(phase != Phase::Disabled);
            root.semantics_handle()
                .set_disabled(phase == Phase::Disabled);
            if phase == Phase::Restored {
                ctx.provide_default_text_style(
                    root.id(),
                    TextStyle {
                        font_size: Some(18.0),
                        color: Some(Brush::Solid(Color::rgb(23, 120, 53))),
                        ..Default::default()
                    },
                )?;
            }
        }
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
}

fn profile_names() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

async fn paint(ui: &UiAutomation, point: (f32, f32), expected: &Value) -> anyhow::Result<()> {
    let rgba: [u8; 4] = serde_json::from_value(expected.clone())?;
    let patch = ui
        .screenshot_logical((point.0 as u32, point.1 as u32, 1, 1))
        .await?;
    anyhow::ensure!(
        patch
            .rgba8()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| *pixel == rgba),
        "at {point:?}: {:?} != {rgba:?}",
        &patch.rgba8()[..4]
    );
    Ok(())
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = profile_names();
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/breadcrumb-render-roots-browser.json"
    ))?;
    let expected = fixture["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("no source profile for {style}/{mode}"))?;
    let idle = Duration::from_secs(2);
    ui.wait_for_id("anchor").visible().await?;
    ui.move_mouse((226.0, 102.0)).await?;
    ui.wait_until_idle(idle).await?;
    for (index, (id, point)) in PROBES.into_iter().enumerate() {
        paint(ui, point, &expected["idle"][index]["color"]).await?;
        if index < 2 {
            let actual = ui.find_by_id(id).await?.snapshot().await?;
            let (width, height): (f32, f32) =
                serde_json::from_value(expected["idle"][index]["size"].clone())?;
            assert_eq!(actual.bounds.center(), Some(point));
            assert_eq!((actual.bounds.width, actual.bounds.height), (width, height));
        }
    }
    std::fs::create_dir_all("artifacts")?;
    let prefix = format!("artifacts/native-breadcrumb-render-roots-{style}-{mode}");
    ui.screenshot_full().await?.save(format!("{prefix}.png"))?;
    for (index, (id, point)) in PROBES.into_iter().enumerate() {
        ui.move_mouse(point).await?;
        ui.wait_until_idle(idle).await?;
        paint(ui, point, &expected["hover"][index]).await?;
        ui.screenshot_full()
            .await?
            .save(format!("{prefix}-{id}.png"))?;
    }
    ui.click(PROBES[0].1, MouseButton::Left).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("status").value("2,0").await?;
    ui.click(PROBES[1].1, MouseButton::Left).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.click(PROBES[2].1, MouseButton::Left).await?;
    let counts = expected["activations"].as_array().unwrap();
    ui.wait_for_id("status")
        .value(format!("{},{}", counts[0], counts[1]))
        .await?;
    let lifecycle = &expected["lifecycle"];
    let point = PROBES[1].1;
    let original_root = ui.find_by_id("button").await?.snapshot().await?.id;
    ui.move_mouse(point).await?;
    ui.wait_until_idle(idle).await?;
    ui.find_by_id("phase").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("phase").value("Disabled,0").await?;
    ui.wait_until_idle(idle).await?;
    paint(ui, point, &lifecycle["stationary"]).await?;
    let disabled = ui.find_by_id("button").await?.snapshot().await?;
    assert!(disabled.disabled && !disabled.invokable && !disabled.focusable);
    ui.click(point, MouseButton::Left).await?;
    ui.find_by_id("anchor").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("phase").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.wait_for_id("phase").value("Disabled,0").await?;
    ui.wait_for_id("status")
        .value(format!("{},{}", counts[0], counts[1]))
        .await?;
    ui.wait_until_idle(idle).await?;
    ui.screenshot_full()
        .await?
        .save(format!("{prefix}-disabled.png"))?;

    ui.move_mouse((226.0, 102.0)).await?;
    ui.wait_until_idle(idle).await?;
    paint(ui, point, &lifecycle["idle"]).await?;
    ui.move_mouse(point).await?;
    ui.wait_until_idle(idle).await?;
    paint(ui, point, &lifecycle["entered"]).await?;
    ui.find_by_id("phase").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("phase").value("Restored,0").await?;
    ui.wait_until_idle(idle).await?;
    paint(ui, point, &lifecycle["restored"]).await?;
    let restored = ui.find_by_id("button").await?.snapshot().await?;
    assert_eq!(restored.id, original_root);
    assert!(!restored.disabled && restored.invokable && restored.focusable);
    ui.click(point, MouseButton::Left).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.wait_for_id("phase")
        .value(format!("Restored,{}", lifecycle["replaced"]))
        .await?;
    ui.wait_for_id("status")
        .value(format!("{},{}", counts[0], counts[1]))
        .await?;
    ui.move_mouse((226.0, 102.0)).await?;
    ui.wait_until_idle(idle).await?;
    paint(ui, point, &lifecycle["restoredIdle"]).await?;
    ui.screenshot_full()
        .await?
        .save(format!("{prefix}-rebound.png"))?;
    println!(
        "Breadcrumb render roots: {style}/{mode}, eleven RGBA samples, native disabled/restored input and rebound text recipe"
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native Breadcrumb render roots".into(),
        width: 260,
        height: 105,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("breadcrumb-render-roots").step(
            "Compare authored SVG paint and native activation against Chromium",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
