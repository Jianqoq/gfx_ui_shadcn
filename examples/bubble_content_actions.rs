//! Operating-system acceptance for native BubbleContent render roots.
#[path = "support/capture.rs"]
mod capture;

use gfx_ui_shadcn::{
    bubble::{Bubble, BubbleContent, BubbleContentRender, BubbleProps, BubbleVariant},
    button::ButtonEvents,
    data::SourceElement,
    dialog::{DialogAction, DialogActionState, DialogButton, DialogButtonProps},
    gfx_ui::{
        self, Brush,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::StateCell,
    },
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

const VARIANTS: [(BubbleVariant, &str); 7] = [
    (BubbleVariant::Default, "default"),
    (BubbleVariant::Secondary, "secondary"),
    (BubbleVariant::Muted, "muted"),
    (BubbleVariant::Tinted, "tinted"),
    (BubbleVariant::Outline, "outline"),
    (BubbleVariant::Ghost, "ghost"),
    (BubbleVariant::Destructive, "destructive"),
];
const LABEL: &str = "Reply to this message";

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}

#[component(hierarchy:row { first { passive_bubble { passive { label } } }
    second { button_bubble { button } } third { link_bubble { link } } })]
struct Row {
    #[child]
    row: Rect,
    #[child]
    first: Rect,
    #[child]
    passive_bubble: Bubble,
    #[child]
    passive: BubbleContent,
    #[child]
    label: Text,
    #[child]
    second: Rect,
    #[child]
    button_bubble: Bubble,
    #[child]
    button: BubbleContentRender<DialogButton>,
    #[child]
    third: Rect,
    #[child]
    link_bubble: Bubble,
    #[child]
    link: BubbleContentRender<TextLink>,
}

impl Row {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        variant: BubbleVariant,
        label: Option<&str>,
        count: &StateCell<u32>,
    ) -> anyhow::Result<()> {
        self.row.flex_direction(flex_row()).gap(px(22.0));
        for column in [&mut self.first, &mut self.second, &mut self.third] {
            column
                .width(px(700.0 / 3.0))
                .flex_direction(flex_column())
                .align_items(align_start());
        }
        for bubble in [
            &mut self.passive_bubble,
            &mut self.button_bubble,
            &mut self.link_bubble,
        ] {
            bubble.configure(
                ctx,
                BubbleProps {
                    variant,
                    ..Default::default()
                },
            )?;
        }
        self.passive.configure(ctx, theme)?;
        self.label.text(LABEL.to_owned());
        self.passive.visible(label.is_some());
        if let Some(label) = label {
            self.passive.automation_id(format!("{label}-passive"));
        }

        let pressed = count.clone();
        self.button.root.configure_action(
            ctx,
            theme,
            DialogButtonProps {
                label: LABEL,
                ..Default::default()
            },
            DialogActionState {
                disabled: &StateCell::new(label.is_none()),
                expanded: None,
                has_popup: false,
            },
            ButtonEvents::new(move |_| {
                pressed.set(pressed.get_val() + 1);
                Ok(())
            }),
        )?;
        self.button
            .configure_render(ctx, theme, SourceElement::Button)?;
        self.button.automation_id(
            label.map_or_else(|| "disabled-button".to_owned(), |id| format!("{id}-button")),
        );

        let opened = count.clone();
        self.link.root.configure(
            ctx,
            theme,
            None,
            TextLinkProps {
                label: LABEL,
                href: label.map(|_| "#message"),
                ..Default::default()
            },
            label
                .map(|_| {
                    TextLinkEvents::new(move |href, _| {
                        anyhow::ensure!(href == "#message");
                        opened.set(opened.get_val() + 1);
                        Ok(())
                    })
                })
                .unwrap_or_default(),
        )?;
        self.link
            .configure_render(ctx, theme, SourceElement::Link)?;
        self.link.automation_id(
            label.map_or_else(|| "placeholder-link".to_owned(), |id| format!("{id}-link")),
        );
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, style, _, mode) = appearance();
        let theme = Theme::new(mode, style);
        let count = StateCell::new(0u32);
        self.root
            .width(px(800.0))
            .height(pct(100.0))
            .pad(px(28.0))
            .gap(px(22.0))
            .flex_direction(flex_column())
            .automation_id("bubble-action")
            .semantic_value(&count);
        self.root
            .surface_mut()
            .color(Brush::Solid(theme.tokens.get_val().background));
        theme.provide_text_style(ctx, self.root.id())?;
        for (variant, label) in VARIANTS
            .map(|(v, n)| (v, Some(n)))
            .into_iter()
            .chain([(BubbleVariant::Default, None)])
        {
            let theme = theme.clone();
            let count = count.clone();
            self.root
                .handle()
                .push_with(move |row: &mut Box<Row>, ctx| {
                    row.configure(ctx, &theme, variant, label, &count)?;
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn count(ui: &UiAutomation) -> anyhow::Result<u32> {
    let value = ui
        .find_by_id("bubble-action")
        .await?
        .snapshot()
        .await?
        .value;
    match value {
        Some(AutomationValue::Number(count)) => Ok(count as u32),
        _ => anyhow::bail!("Bubble fixture lost its activation counter"),
    }
}

async fn screenshot(ui: &UiAutomation, path: String) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.render_frame().await?;
    ui.screenshot_full().await?.save(path)?;
    Ok(())
}

async fn run(ui: &UiAutomation, prefix: &str) -> anyhow::Result<()> {
    const PARK: (f32, f32) = (834.0, 690.0);
    const INACTIVE: [&str; 2] = ["disabled-button", "placeholder-link"];
    ui.wait_for_id("placeholder-link").visible().await?;
    ui.move_mouse(PARK).await?;
    screenshot(ui, format!("{prefix}-idle.png")).await?;
    let initial = ui.semantics_snapshot().await?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&capture::metrics(&initial))?,
    )?;

    for id in VARIANTS
        .iter()
        .flat_map(|(_, label)| ["passive", "button", "link"].map(|part| format!("{label}-{part}")))
        .chain(INACTIVE.map(str::to_owned))
    {
        let node = initial.unique_node_by_automation_id(&id).unwrap();
        let inactive = id.ends_with("-passive") || INACTIVE.contains(&id.as_str());
        anyhow::ensure!(
            node.focusable != inactive && node.invokable != inactive,
            "{id}"
        );
        if !inactive {
            let expected = if id.ends_with("-button") {
                SemanticRole::Button
            } else {
                SemanticRole::Link
            };
            anyhow::ensure!(node.role == expected, "wrong render role for {id}");
        }
        let b = node.bounds;
        ui.move_mouse((b.x + b.width * 0.5, b.y + b.height * 0.5))
            .await?;
        screenshot(ui, format!("{prefix}-{id}-hover.png")).await?;
    }

    ui.move_mouse(PARK).await?;
    for (_, variant) in VARIANTS {
        for part in ["button", "link"] {
            let id = format!("{variant}-{part}");
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            ui.wait_for_id(&id).focused(true).await?;
            screenshot(ui, format!("{prefix}-{id}-focus.png")).await?;
            if variant == "default" {
                ui.press_key(Key::Named(NamedKey::Enter)).await?;
                anyhow::ensure!(count(ui).await? == if part == "button" { 1 } else { 3 });
                ui.press_key(Key::Named(NamedKey::Space)).await?;
                anyhow::ensure!(count(ui).await? == if part == "button" { 2 } else { 3 });
            }
        }
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    let after = ui.semantics_snapshot().await?;
    for id in INACTIVE {
        let node = after.unique_node_by_automation_id(id).unwrap();
        anyhow::ensure!(!node.focused && !node.focusable && !node.invokable, "{id}");
        let b = node.bounds;
        ui.click(
            (b.x + b.width * 0.5, b.y + b.height * 0.5),
            MouseButton::Left,
        )
        .await?;
        anyhow::ensure!(count(ui).await? == 3, "inactive {id} was activated");
    }
    println!(
        "23 native hover samples and 14 focused states. Native button/link activated 3 times."
    );
    Ok(())
}

fn appearance() -> (&'static str, Style, &'static str, Mode) {
    let (style_name, style) = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        ("vega", Style::Vega)
    } else {
        ("nova", Style::Nova)
    };
    let (mode_name, mode) = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        ("dark", Mode::Dark)
    } else {
        ("light", Mode::Light)
    };
    (style_name, style, mode_name, mode)
}

fn main() -> anyhow::Result<()> {
    let (style, _, mode, _) = appearance();
    let mut window = Window::new(WindowConfig {
        title: "Native BubbleContent actions".into(),
        width: 840,
        height: 700,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("bubble-action").step(
                "native paint, Tab order and activation",
                move |ui| async move {
                    run(
                        &ui,
                        &format!("artifacts/native-bubble-action-{style}-{mode}"),
                    )
                    .await
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
