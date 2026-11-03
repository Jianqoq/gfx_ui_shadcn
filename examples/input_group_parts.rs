//! Actual native parts, independently compared with untouched official Input Group exports.
use gfx_ui_shadcn::{
    button::ButtonVariant,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, Text},
        input::{Key, NamedKey},
        interaction::keyboard::input::KeyInput,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::{TextStyle, TextWeight},
        var::State,
    },
    input_group::{
        InputGroupButton, InputGroupButtonEvents, InputGroupButtonProps, InputGroupButtonSize,
        InputGroupText,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg>"#;
fn choice() -> (String, String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_GROUP_SIZE").unwrap_or_else(|_| "xs".into()),
        std::env::var("SHADCN_GROUP_VARIANT").unwrap_or_else(|_| "ghost".into()),
    )
}
#[component(hierarchy:root {action note {icon copy} status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    action: InputGroupButton,
    #[child]
    note: InputGroupText,
    #[child]
    icon: Svg,
    #[child]
    copy: Text,
    #[child]
    status: Rect,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, size, variant) = choice();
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
        theme
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(16.))
            .color(theme.tokens.get_val().background);
        ctx.provide_text_style(
            self.root.id(),
            TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(32.),
                line_height: Some(44.),
                weight: Some(TextWeight::MEDIUM),
                ..Default::default()
            },
        )?;
        let size = match size.as_str() {
            "xs" => InputGroupButtonSize::Xs,
            "sm" => InputGroupButtonSize::Sm,
            "icon-xs" => InputGroupButtonSize::IconXs,
            "icon-sm" => InputGroupButtonSize::IconSm,
            _ => anyhow::bail!("Unknown group button size"),
        };
        let variant = match variant.as_str() {
            "ghost" => ButtonVariant::Ghost,
            "default" => ButtonVariant::Default,
            "outline" => ButtonVariant::Outline,
            _ => anyhow::bail!("Unknown group button variant"),
        };
        let icon = matches!(
            size,
            InputGroupButtonSize::IconXs | InputGroupButtonSize::IconSm
        );
        let count = State::new("0".to_owned());
        let output = count.clone();
        self.action.configure(
            ctx,
            &theme,
            InputGroupButtonProps {
                label: if icon { "" } else { "Send" },
                size,
                variant,
                leading_icon: icon.then_some(PLUS),
                accessible_name: Some("Send"),
                ..Default::default()
            },
            InputGroupButtonEvents::new(move |_| {
                let current = output.get_ref().parse::<u32>()?;
                output.set((current + 1).to_string());
                Ok(())
            }),
        )?;
        self.action.automation_id("action");
        self.note.configure(ctx, &theme)?;
        self.note.automation_id("note");
        self.icon.data(PLUS)?;
        self.icon
            .width(px(16.))
            .height(px(16.))
            .flex_shrink(0.)
            .current_color(theme.tokens.get_val().muted_foreground)
            .automation_id("icon");
        self.icon.semantics_handle().set_excluded(true);
        self.copy.text("USD".to_owned()).automation_id("copy");
        self.status
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .automation_id("count")
            .semantic_value(&count);
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct PartsApp {
    window: Window<Scene>,
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let mut parts = serde_json::Map::new();
    for id in ["action", "note", "copy"] {
        let n = ui.find_by_id(id).await?.snapshot().await?;
        let b = n.bounds;
        parts.insert(
            id.to_owned(),
            json!({"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}),
        );
    }
    let action = ui.find_by_id("action").await?.snapshot().await?;
    let counter = ui.find_by_id("count").await?.snapshot().await?;
    let Some(AutomationValue::Text(count)) = counter.value else {
        anyhow::bail!("Missing actual activation count")
    };
    Ok(
        json!({"focused":if action.focused{Some("action")}else{None},"count":count.parse::<u32>()?,"parts":parts}),
    )
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, size, variant) = choice();
    let prefix = format!("artifacts/native-input-group-parts-{style}-{mode}-{size}-{variant}");
    ui.wait_for_id("action").visible().await?;
    ui.move_mouse((380., 160.)).await?;
    let mut phases = Vec::new();
    for op in ["initial", "hover", "focus", "space-down", "space-up"] {
        match op {
            "hover" => {
                let n = ui.find_by_id("action").await?.snapshot().await?;
                let b = n.bounds;
                ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2.))
                    .await?;
            }
            "focus" => {
                ui.move_mouse((380., 160.)).await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
            "space-down" => {
                ui.key(KeyInput::pressed(Key::Named(NamedKey::Space)))
                    .await?
            }
            "space-up" => {
                ui.key(KeyInput::released(Key::Named(NamedKey::Space)))
                    .await?
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"size":size,"variant":variant,"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/input-group-parts-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Input Group parts".into(),
        width: 400,
        height: 180,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("input-group-parts")
                .step("Actual hover, keyboard focus and Space activation", capture),
        );
    }
    AppRunner::new(PartsApp { window }).run(())
}
