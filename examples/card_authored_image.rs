//! Official Card image selectors applied to an application-owned native image root.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardImage,
        CardImageRender, CardImageSurface, CardProps, CardSectionProps, CardSize, CardTitle,
    },
    data::{DataAttributes, SourceElement},
    gfx_ui::{
        self, Brush,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        utils::brush::ImageBrush,
        var::{StateCell, batch},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{cell::Cell, collections::BTreeMap, path::PathBuf, time::Duration};

const PARTS: [&str; 11] = [
    "card",
    "media",
    "header",
    "title",
    "description",
    "action",
    "details",
    "content",
    "footer",
    "done",
    "tail",
];

#[component(hierarchy:root)]
struct Cover {
    #[child]
    root: Rect,
}

impl CardImageSurface for Cover {
    fn card_image_surface_mut(&mut self) -> &mut Rect {
        self.root.as_mut()
    }
}

#[component(hierarchy:root {
    cycle
    card {
        media
        header { title { title_text } description { description_text } action { details } }
        content { block }
        footer { done }
        tail
    }
}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    cycle: Button,
    #[child]
    card: Card,
    #[child]
    media: DataAttributes<CardImageRender<Cover>>,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    title_text: Text,
    #[child]
    description: CardDescription,
    #[child]
    description_text: Text,
    #[child]
    action: CardAction,
    #[child]
    details: Button,
    #[child]
    content: CardContent,
    #[child]
    block: Rect,
    #[child]
    footer: CardFooter,
    #[child]
    done: Button,
    #[child]
    tail: CardImage,
    #[default(StateCell::new(0))]
    stage: StateCell<u8>,
    #[default(None)]
    prepared_stage: Option<u8>,
}

fn appearance() -> (Style, Mode) {
    (
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        },
        if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        },
    )
}

fn media(surface: &mut Rect, name: &str) -> anyhow::Result<()> {
    surface
        .width(px(84.0))
        .height(px(32.0))
        .margin_left(px(24.0))
        .color(Brush::Image(ImageBrush::from_rgba8(
            1,
            1,
            vec![66, 135, 200, 255],
        )?));
    let semantics = surface.semantics_handle();
    semantics.set_role(SemanticRole::Image);
    semantics.set_name(name);
    Ok(())
}

fn button(label: &str, variant: ButtonVariant) -> ButtonProps<'_> {
    ButtonProps {
        label,
        variant,
        size: ButtonSize::Sm,
        ..Default::default()
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = appearance();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);

        let width = StateCell::new(Dimension::length(194.0));
        let size = StateCell::new(CardSize::Default);
        self.card.configure(
            ctx,
            &theme,
            CardProps {
                size_source: Some(&size),
                ..Default::default()
            },
        )?;
        self.card
            .automation_id("card")
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(66.0))
            .width(&width);
        self.media.root.configure(ctx, &theme)?;
        media(self.media.root.root.root.as_mut(), "Workspace cover")?;
        self.media.automation_id("media");
        self.tail.configure(ctx, &theme)?;
        media(self.tail.root.as_mut(), "Workspace footer")?;
        self.tail.automation_id("tail");
        self.header
            .configure(ctx, &theme, CardSectionProps::default())?;
        self.header.automation_id("header");
        self.title.configure(ctx, &theme)?;
        self.title.automation_id("title");
        self.title_text.text("Profile".to_owned());
        self.description.configure(ctx, &theme)?;
        self.description.automation_id("description");
        self.description_text.text("Settings".to_owned());
        self.action.configure(ctx, &theme)?;
        self.action.automation_id("action");
        let opens = Cell::new(0);
        let semantics = self.details.root.semantics_handle();
        self.details.configure(
            ctx,
            &theme,
            button("Open", ButtonVariant::Outline),
            ButtonEvents::new(move |_| {
                let count = opens.get() + 1;
                opens.set(count);
                semantics.set_name(format!("Open ({count})"));
                Ok(())
            }),
        )?;
        self.details.automation_id("details");
        self.content.configure(ctx, &theme)?;
        self.content.automation_id("content");
        self.block.height(px(16.0));
        self.footer
            .configure(ctx, &theme, CardSectionProps::default())?;
        self.footer.automation_id("footer");
        self.done.configure(
            ctx,
            &theme,
            button("Done", ButtonVariant::Default),
            ButtonEvents::default(),
        )?;
        self.done.automation_id("done");

        let stage = self.stage.clone();
        self.cycle.configure(
            ctx,
            &theme,
            button("Change image", ButtonVariant::Outline),
            ButtonEvents::new(move |_| {
                let next = (stage.get_val() + 1) % 4;
                let is_small = next >= 2;
                batch(|| {
                    stage.set(next);
                    size.set(if is_small {
                        CardSize::Sm
                    } else {
                        CardSize::Default
                    });
                    width.set(Dimension::length(if is_small { 150.0 } else { 194.0 }));
                });
                Ok(())
            }),
        )?;
        self.cycle
            .automation_id("cycle")
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(20.0));
        Ok(())
    }
}

impl Scene {
    fn prepare(&mut self, ctx: &BuildContext) -> anyhow::Result<()> {
        let stage = self.stage.get_val();
        if self.prepared_stage == Some(stage) {
            return Ok(());
        }
        let is_image = stage.is_multiple_of(2);
        self.media
            .set_source_element(ctx, (!is_image).then_some(SourceElement::Other))?;
        let semantics = self.media.root.root.root.semantics_handle();
        if is_image {
            semantics.set_role(SemanticRole::Image);
            semantics.set_name("Workspace cover");
        } else {
            semantics.set_role(SemanticRole::Generic);
            semantics.clear_name();
        }
        self.prepared_stage = Some(stage);
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = appearance();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let directory = std::env::var_os("SHADCN_CARD_IMAGE_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/card-authored-image".into());
    std::fs::create_dir_all(&directory)?;
    let stem = directory.join(format!("native-{style}-{mode}"));
    let timeout = Duration::from_secs(3);
    ui.wait_for_id("tail").visible().await?;
    ui.wait_until_idle(timeout).await?;
    let original = ui.semantics_snapshot().await?;
    let mut states = Vec::new();
    for phase in ["image", "other", "small-image", "small-other", "restored"] {
        if phase != "image" {
            ui.find_by_id("cycle").await?.click().await?;
        }
        ui.move_mouse((350.0, 370.0)).await?;
        ui.wait_until_idle(timeout).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut layout = BTreeMap::new();
        for id in PARTS {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            let initial = original.unique_node_by_automation_id(id).unwrap();
            assert_eq!(node.id, initial.id, "{id} replaced during {phase}");
            let b = node.bounds;
            layout.insert(id, [b.x, b.y, b.width, b.height]);
        }
        let media = snapshot.unique_node_by_automation_id("media").unwrap();
        let is_image = ["image", "small-image", "restored"].contains(&phase);
        assert_eq!(media.role == SemanticRole::Image, is_image);
        assert_eq!(media.name.as_deref(), is_image.then_some("Workspace cover"));
        let tail = snapshot.unique_node_by_automation_id("tail").unwrap();
        assert_eq!(tail.role, SemanticRole::Image);
        assert_eq!(tail.name.as_deref(), Some("Workspace footer"));
        let padding = layout["media"][1] - layout["card"][1];
        states.push(json!({ "phase": phase, "layout": layout, "topPadding": padding }));
        ui.screenshot_full()
            .await?
            .save(directory.join(format!("native-{style}-{mode}-{phase}.png")))?;
    }
    assert_eq!(states[0]["layout"], states[4]["layout"]);
    ui.wait_for_id("cycle").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("details").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.find_by_id("details").await?.click().await?;
    let details = ui.find_by_id("details").await?.snapshot().await?;
    assert_eq!(details.name.as_deref(), Some("Open (2)"));
    std::fs::write(
        stem.with_extension("json"),
        serde_json::to_vec_pretty(
            &json!({ "style": style, "mode": mode, "states": states, "activations": 2 }),
        )?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Card authored images".into(),
        width: 368,
        height: 384,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("card-authored-image").step("authored image selectors", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
