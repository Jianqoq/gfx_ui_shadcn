//! Native Card action, description, footer and size selectors changing on retained roots.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardProps,
        CardSectionProps, CardSize, CardTitle,
    },
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        var::{State, StateCell, batch},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{cell::Cell, collections::BTreeMap, time::Duration};

const PARTS: [&str; 10] = [
    "card",
    "header",
    "title",
    "description",
    "action",
    "details",
    "content",
    "body",
    "footer",
    "continue",
];

#[component(hierarchy:root {
    cycle
    card {
        header { title { title_text } description { description_text } action { details } }
        content { body }
        footer { resume }
    }
})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    cycle: Button,
    #[child]
    card: DataAttributes<Card>,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    title_text: Text,
    #[child]
    description: DataAttributes<CardDescription>,
    #[child]
    description_text: Text,
    #[child]
    action: DataAttributes<CardAction>,
    #[child]
    details: Button,
    #[child]
    content: CardContent,
    #[child]
    body: Text,
    #[child]
    footer: DataAttributes<CardFooter>,
    #[child]
    resume: Button,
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

fn small_button(label: &str, variant: ButtonVariant) -> ButtonProps<'_> {
    ButtonProps {
        label,
        size: ButtonSize::Sm,
        variant,
        ..Default::default()
    }
}

impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style) = mode_style();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);

        let size = State::new(Attributes::default().without("size"));
        let slots = State::new(Attributes::default().without("slot"));
        let footer_visible = StateCell::new(false);
        self.card.root.configure(
            ctx,
            &theme,
            CardProps {
                size: CardSize::Sm,
                ..Default::default()
            },
        )?;
        self.card.configure(ctx, &size)?;
        self.card.width(px(352.0)).automation_id("card");

        self.header
            .configure(ctx, &theme, CardSectionProps::default())?;
        self.header.automation_id("header");
        self.title.configure(ctx, &theme)?;
        self.title.automation_id("title");
        self.title_text.text("Saved workspace".to_owned());

        self.description.root.configure(ctx, &theme)?;
        self.description.configure(ctx, &slots)?;
        self.description.automation_id("description");
        self.description_text.text("Resume your review".to_owned());

        self.action.root.configure(ctx, &theme)?;
        self.action.configure(ctx, &slots)?;
        self.action.automation_id("action");
        let activations = Cell::new(0);
        let details_name = State::new("Details".to_owned());
        let published_name = details_name.clone();
        self.details.configure(
            ctx,
            &theme,
            small_button("Details", ButtonVariant::Outline),
            ButtonEvents::new(move |_| {
                let n = activations.get() + 1;
                activations.set(n);
                published_name.set(format!("Details ({n})"));
                Ok(())
            }),
        )?;
        self.details
            .automation_id("details")
            .accessible_name(&details_name);

        self.content.configure(ctx, &theme)?;
        self.content.automation_id("content");
        self.body
            .text("One active replay".to_owned())
            .automation_id("body");
        self.footer
            .root
            .configure(ctx, &theme, CardSectionProps::default())?;
        self.footer.configure(ctx, &slots)?;
        self.footer.automation_id("footer").visible(&footer_visible);
        self.resume.configure(
            ctx,
            &theme,
            small_button("Continue", ButtonVariant::Default),
            ButtonEvents::default(),
        )?;
        self.resume.automation_id("continue");

        let step = Cell::new(0);
        self.cycle.configure(
            ctx,
            &theme,
            small_button("Cycle card", ButtonVariant::Outline),
            ButtonEvents::new(move |_| {
                let next = (step.get() + 1) % 3;
                step.set(next);
                batch(|| {
                    let (card, sections) = if next == 0 {
                        (
                            Attributes::default().without("size"),
                            Attributes::default().without("slot"),
                        )
                    } else {
                        (Attributes::default(), Attributes::default())
                    };
                    size.set_if_changed(card);
                    slots.set_if_changed(sections);
                    footer_visible.set_if_changed(next == 1);
                });
                Ok(())
            }),
        )?;
        self.cycle.automation_id("cycle");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (mode, style) = mode_style();
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let style_name = if style == Style::Vega { "vega" } else { "nova" };
    let file = format!("artifacts/native-card-structure-{style_name}-{mode}");
    let timeout = Duration::from_secs(3);
    ui.wait_for_id("title").visible().await?;
    ui.wait_until_idle(timeout).await?;
    let first = ui.semantics_snapshot().await?;
    let mut phases = BTreeMap::new();
    for phase in ["initial", "expanded", "hidden", "restored"] {
        if phase != "initial" {
            ui.find_by_id("cycle").await?.click().await?;
            ui.wait_until_idle(timeout).await?;
        }
        let snapshot = ui.semantics_snapshot().await?;
        let mut layout = BTreeMap::new();
        for id in PARTS {
            let node = snapshot
                .unique_node_by_automation_id(id)
                .filter(|node| node.visible);
            if let Some(original) = first.unique_node_by_automation_id(id)
                && let Some(current) = node
            {
                assert_eq!(original.id, current.id, "{id} remounted in {phase}");
            }
            layout.insert(
                id,
                node.map(|node| {
                    let b = node.bounds;
                    [b.x, b.y, b.width, b.height]
                }),
            );
        }
        let title = snapshot.unique_node_by_automation_id("title").unwrap();
        assert_eq!(title.heading_level, None);
        let card = layout["card"].unwrap();
        let last = layout["footer"].or(layout["content"]).unwrap();
        let padding = [
            layout["header"].unwrap()[1] - card[1],
            card[1] + card[3] - last[1] - last[3],
        ];
        let small = matches!(phase, "expanded" | "hidden");
        let spacing = style.card_spacing(small);
        assert_eq!(
            padding,
            [
                spacing,
                if style == Style::Nova && small {
                    0.0
                } else {
                    spacing
                }
            ]
        );
        assert_eq!(layout["footer"].is_some(), phase == "expanded");
        phases.insert(phase, json!({ "layout": layout, "padding": padding }));
        if matches!(phase, "initial" | "expanded") {
            ui.move_mouse((410.0, 390.0)).await?;
            ui.screenshot_full()
                .await?
                .save(format!("{file}-{phase}.png"))?;
        }
    }
    assert_eq!(phases["initial"], phases["restored"]);

    ui.wait_for_id("cycle").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("details").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.find_by_id("details").await?.click().await?;
    let details = ui.find_by_id("details").await?.snapshot().await?;
    assert_eq!(details.name.as_deref(), Some("Details (2)"));

    std::fs::write(
        format!("{file}.json"),
        serde_json::to_vec_pretty(&json!({
            "phases": phases, "activations": 2
        }))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Card structure".into(),
        width: 420,
        height: 400,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-card-structure")
                .step("Card structure, state and keyboard", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
