//! Real Windows hover and activation evidence for automatic MarkerContent link styles.
use gfx_ui_shadcn::{
    data::{DataAttributes, SourceElement},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        text::TextStyle,
        var::{State, StateCell},
    },
    marker::MarkerContent,
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const OUTPUT: &str = "artifacts/marker-content-links";
const LINKS: [&str; 3] = ["direct", "nested", "role"];

#[component(hierarchy:root {direct_content {direct} nested_content {wrapper {nested}} role_content {role} count})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    direct_content: MarkerContent,
    #[child]
    direct: TextLink,
    #[child]
    nested_content: MarkerContent,
    #[child]
    wrapper: Rect,
    #[child]
    nested: TextLink,
    #[child]
    role_content: MarkerContent,
    #[child]
    role: DataAttributes<TextLink>,
    #[child]
    count: Text,
}

impl WidgetInit for Scene {
    type Args<'a> = Value;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Value) -> anyhow::Result<()> {
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.provide_text_style(ctx, self.id())?;
        let tokens = theme.tokens.get_val();
        ctx.provide_text_style(
            self.id(),
            TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                color: Some(gfx_ui::Brush::Solid(tokens.muted_foreground)),
                ..Default::default()
            },
        )?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(tokens.background);
        for content in [
            &mut self.direct_content,
            &mut self.nested_content,
            &mut self.role_content,
        ] {
            content.configure(ctx)?;
        }
        self.wrapper.flex_direction(flex_row());
        let count = StateCell::new(0u32);
        let label = State::new("0".to_owned());
        self.count
            .text(&label)
            .semantic_value(&label)
            .automation_id("count");
        for (link, id, text, href) in [
            (
                self.direct.as_mut(),
                "direct",
                "Direct link",
                Some("#details"),
            ),
            (
                self.nested.as_mut(),
                "nested",
                "Nested link",
                Some("#nested"),
            ),
            (self.role.root.as_mut(), "role", "Role link", None),
        ] {
            let value = count.clone();
            let label = label.clone();
            let events = if href.is_some() {
                TextLinkEvents::new(move |_, _| {
                    value.set(value.get_val() + 1);
                    label.set(value.get_val().to_string());
                    Ok(())
                })
            } else {
                TextLinkEvents::default()
            };
            link.configure(
                ctx,
                &theme,
                None,
                TextLinkProps {
                    label: text,
                    href,
                    accessible_name: None,
                },
                events,
            )?;
            link.width(Dimension::fit_content())
                .height(px(20.0))
                .align_items(align_center());
            link.automation_id(id);
        }
        self.role
            .set_source_element(ctx, Some(SourceElement::Other))?;
        self.role.semantic_role(SemanticRole::Link);
        self.role.interaction_handle().set_focus_target(true);
        Ok(())
    }
}

async fn replay(ui: UiAutomation, profile: Value) -> anyhow::Result<()> {
    let style = profile["style"].as_str().unwrap();
    let mode = profile["mode"].as_str().unwrap();
    ui.wait_for_id("direct").visible().await?;
    let mut frames = Vec::new();
    let mut identities = BTreeMap::new();
    for phase in ["rest", "direct", "nested", "role"] {
        let point = if phase == "rest" {
            (348.0, 208.0)
        } else {
            ui.find_by_id(phase)
                .await?
                .snapshot()
                .await?
                .bounds
                .center()
                .unwrap()
        };
        ui.move_mouse(point).await?;
        ui.render_frame().await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut boxes = BTreeMap::new();
        for id in LINKS {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            anyhow::ensure!(*identities.entry(id).or_insert(node.id) == node.id);
            let bounds = node.bounds;
            boxes.insert(
                id,
                json!({
                    "x": bounds.x, "y": bounds.y, "width": bounds.width, "height": bounds.height,
                }),
            );
        }
        frames.push(json!({ "phase": phase, "boxes": boxes }));
        ui.screenshot_full()
            .await?
            .save(format!("{OUTPUT}/native-{style}-{mode}-{phase}.png"))?;
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    anyhow::ensure!(ui.find_by_id("direct").await?.snapshot().await?.focused);
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    let observed = ui.find_by_id("count").await?.snapshot().await?;
    anyhow::ensure!(observed.value == Some(AutomationValue::Text("1".to_owned())));
    ui.find_by_id("nested").await?.click().await?;
    let observed = ui.find_by_id("count").await?.snapshot().await?;
    anyhow::ensure!(observed.value == Some(AutomationValue::Text("2".to_owned())));
    std::fs::write(
        format!("{OUTPUT}/native-{style}-{mode}.json"),
        serde_json::to_string_pretty(&frames)? + "\n",
    )?;
    println!("{style}/{mode}: MarkerContent anchors retained their pointer and keyboard actions");
    Ok(())
}

#[app(hierarchy:window,args:Value)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let index = std::env::var("SHADCN_PROFILE")
        .unwrap_or_else(|_| "0".into())
        .parse::<usize>()?;
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/marker-content-links-browser.json"
    ))?;
    for (file, digest) in oracle["sources"].as_object().unwrap() {
        anyhow::ensure!(
            digest == &format!("{:x}", Sha256::digest(std::fs::read(file)?)),
            "Browser capture source changed: {file}"
        );
    }
    let profile = oracle["profiles"]
        .get(index)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Unknown profile"))?;
    let capture = profile.clone();
    std::fs::create_dir_all(OUTPUT)?;
    let window = Window::new(WindowConfig {
        title: "MarkerContent links".into(),
        width: 360,
        height: 220,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("marker-content-links")
            .step("Hover and activate real links", move |ui| {
                replay(ui, capture.clone())
            }),
    );
    AppRunner::new(Demo { window }).run(profile)
}
