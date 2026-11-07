//! Pinned-source composition, pointer inheritance and live ancestor-context acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, Text},
        input::{Key, MouseButton, NamedKey},
        interaction::PointerEvents,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    kbd::{Kbd, KbdGroup, KbdProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::time::Duration;

const COMMAND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3-3h12a3 3 0 1 0-3-3"/></svg>"#;
const PARTS: [&str; 13] = [
    "group",
    "ctrl",
    "command",
    "composed",
    "literal",
    "nested",
    "authored",
    "context",
    "tooltip",
    "controls",
    "toggle",
    "join-first",
    "join-second",
];
fn profile() -> (Mode, Style) {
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
#[component(hierarchy:root {heading group command composed {literal wrapper {nested} authored} context {tooltip} controls {inert active} toggle actions})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    group: KbdGroup,
    #[child]
    command: Kbd,
    #[child]
    composed: Kbd,
    #[child]
    literal: Text,
    #[child]
    wrapper: Rect,
    #[child]
    nested: Svg,
    #[child]
    authored: Svg,
    #[child]
    context: DataAttributes<Rect>,
    #[child]
    tooltip: Kbd,
    #[child]
    controls: Kbd,
    #[child]
    inert: Button,
    #[child]
    active: Button,
    #[child]
    toggle: Button,
    #[child]
    actions: Text,
}
impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style) = profile();
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        // Author the same body context as the browser scene; KbdGroup's raw text inherits it.
        ctx.provide_text_style(
            self.id(),
            TextStyle {
                font_size: Some(14.),
                line_height: Some(20.),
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
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Keyboard hints".to_owned())
            .font_size(16.)
            .line_height(24.)
            .weight(TextWeight::MEDIUM);
        for (index, label) in ["Ctrl", "Shift", "K"].into_iter().enumerate() {
            if index > 0 {
                self.group
                    .root
                    .handle()
                    .push_with::<Text, _>(move |text, _| {
                        text.text("+".to_owned()).automation_id(if index == 1 {
                            "join-first"
                        } else {
                            "join-second"
                        });
                        Ok(())
                    })?;
            }
            let theme = theme.clone();
            self.group
                .root
                .handle()
                .push_with::<Kbd, _>(move |key, _| {
                    key.configure(
                        &theme,
                        KbdProps {
                            label,
                            ..Default::default()
                        },
                    )?;
                    if label == "Ctrl" {
                        key.automation_id("ctrl");
                    }
                    Ok(())
                })?;
        }
        self.group.automation_id("group");
        self.command.configure(
            &theme,
            KbdProps {
                label: "K",
                icon: Some(COMMAND),
            },
        )?;
        self.command.automation_id("command");
        self.composed.configure(&theme, KbdProps::default())?;
        self.composed.automation_id("composed");
        self.literal.text("Alt".to_owned()).automation_id("literal");
        self.wrapper
            .flex_direction(flex_row())
            .align_items(align_center());
        self.nested.data(COMMAND)?;
        self.nested.automation_id("nested");
        self.authored.data(COMMAND)?;
        self.authored
            .width(px(20.))
            .height(px(10.))
            .current_color(gfx_ui::Color::rgb(234, 87, 56))
            .automation_id("authored");
        let context = State::new(Attributes::default().with("slot", "tooltip-content"));
        self.context.configure(ctx, &context)?;
        self.context
            .root
            .width(px(200.))
            .height(px(36.))
            .pad(px(8.))
            .flex_direction(flex_row())
            .align_items(align_center())
            .color(theme.tokens.get_val().foreground)
            .automation_id("context");
        self.tooltip.configure(
            &theme,
            KbdProps {
                label: "Esc",
                ..Default::default()
            },
        )?;
        self.tooltip.automation_id("tooltip");
        self.controls.configure(&theme, KbdProps::default())?;
        self.controls.root.height(px(32.)).automation_id("controls");
        let count = StateCell::new(0u32);
        let label = State::new("0".to_owned());
        self.actions
            .text(&label)
            .font_size(12.)
            .line_height(16.)
            .automation_id("actions")
            .semantic_value(&label);
        for (button, name) in [(&mut self.inert, "inert"), (&mut self.active, "active")] {
            let count = count.clone();
            let reading = label.clone();
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: if name == "inert" { "Inert" } else { "Active" },
                    size: ButtonSize::Xs,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    count.set(count.get_val() + 1);
                    reading.set(count.get_val().to_string());
                    Ok(())
                }),
            )?;
            button.automation_id(name);
        }
        self.active.set_pointer_events(PointerEvents::Auto);
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle context",
                size: ButtonSize::Sm,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                context.set(if context.get_ref().get("slot").is_some() {
                    Attributes::default()
                } else {
                    Attributes::default().with("slot", "tooltip-content")
                });
                Ok(())
            }),
        )?;
        self.toggle.automation_id("toggle");
        Ok(())
    }
}
async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("nested").visible().await?;
    let (mode, style) = profile();
    let scene = format!(
        "kbd-composition-{}-{}",
        if style == Style::Nova { "nova" } else { "vega" },
        if mode == Mode::Light { "light" } else { "dark" }
    );
    let mut frames = Vec::new();
    for phase in ["tooltip", "plain"] {
        ui.move_mouse((475., 355.)).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut boxes = serde_json::Map::new();
        for part in PARTS {
            let b = snapshot
                .unique_node_by_automation_id(part)
                .ok_or_else(|| anyhow::anyhow!("Missing {part}"))?
                .bounds;
            boxes.insert(part.to_owned(), json!([b.x, b.y, b.width, b.height]));
        }
        frames.push(json!({"phase":phase,"boxes":boxes}));
        ui.screenshot_full()
            .await?
            .save(format!("artifacts/native-{scene}-{phase}.png"))?;
        ui.find_by_id("toggle").await?.click().await?;
    }
    let snapshot = ui.semantics_snapshot().await?;
    let inert = snapshot.unique_node_by_automation_id("inert").unwrap();
    let active = snapshot.unique_node_by_automation_id("active").unwrap();
    anyhow::ensure!(inert.focusable && active.focusable && !inert.disabled && !active.disabled);
    let count = |snapshot: &gfx_ui::semantics::AutomationSnapshot| {
        snapshot
            .unique_node_by_automation_id("actions")
            .and_then(|node| node.value.as_ref())
            .cloned()
    };
    let before = count(&snapshot);
    ui.click(inert.bounds.center().unwrap(), MouseButton::Left)
        .await?;
    anyhow::ensure!(
        count(&ui.semantics_snapshot().await?) == before,
        "Inherited pointer-none child accepted a mouse click"
    );
    ui.find_by_id("active").await?.click().await?;
    anyhow::ensure!(
        count(&ui.semantics_snapshot().await?) == Some(AutomationValue::Text("1".to_owned())),
        "Explicit Auto child did not activate"
    );
    // The inert control remains in keyboard order and accepts native keyboard activation.
    ui.set_modifiers(gfx_ui::input::ModifiersState::SHIFT)
        .await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(Default::default()).await?;
    anyhow::ensure!(ui.find_by_id("inert").await?.snapshot().await?.focused);
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(count(&snapshot) == Some(AutomationValue::Text("2".to_owned())));
    std::fs::write(
        format!("artifacts/native-{scene}.json"),
        serde_json::to_string_pretty(&frames)? + "\n",
    )?;
    println!(
        "{scene}: root composition, inherited pointer policy and keyboard activation verified"
    );
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}
fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let mut window = Window::new(WindowConfig {
        title: "Keyboard hint composition".into(),
        width: 480,
        height: 360,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("kbd-composition").step("Composition and input", verify),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
