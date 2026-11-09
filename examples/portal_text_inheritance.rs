//! Real-window text inheritance across physical Portal roots, compared with pinned source.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{Card, CardContent, CardFooter, CardProps, CardSectionProps},
    dialog::DialogPortal,
    gfx_ui::{
        self, Brush, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::{Family, TextAlign, TextStyle, TextStyleReading, TextStyleScope, TextWeight},
        var::{Derived, DerivedCell, State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

#[component(hierarchy:root {text})]
struct Footer {
    #[child]
    root: CardFooter,
    #[child]
    text: Text,
}
#[component(hierarchy:root {card {content {copy} portal} controls {reset logical body local hidden}}, after_prepare:record)]
struct Showcase {
    #[child]
    root: Rect,
    #[child]
    card: Card,
    #[child]
    content: CardContent,
    #[child]
    copy: Text,
    #[child]
    portal: DialogPortal<Footer>,
    #[child]
    controls: Rect,
    #[child]
    reset: Button,
    #[child]
    logical: Button,
    #[child]
    body: Button,
    #[child]
    local: Button,
    #[child]
    hidden: Button,
    #[default(StateCell::new(0u8))]
    phase: StateCell<u8>,
    #[default(State::new(String::new()))]
    metrics: State<String>,
    #[default(None)]
    card_display: Option<DerivedCell<gfx_ui::lib::taffy::Display>>,
    #[default(None)]
    reading: Option<TextStyleReading>,
}
fn appearance() -> (String, String, Theme) {
    let skin = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if skin == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (skin, mode, theme)
}
impl WidgetInit for Showcase {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = appearance().2;
        theme.provide_window_text_style(ctx)?;
        let phase = self.phase.clone();
        ctx.provide_window_text_style(Derived::computed_eq([phase.dependency()], move || {
            let custom = phase.get_val() >= 2;
            TextStyle {
                font_size: Some(if custom { 18. } else { 14. }),
                line_height: Some(if custom { 26.0.into() } else { 20.0.into() }),
                weight: Some(if custom {
                    TextWeight::MEDIUM
                } else {
                    TextWeight::NORMAL
                }),
                align: Some(if custom {
                    TextAlign::Center
                } else {
                    TextAlign::Left
                }),
                color: custom.then(|| Brush::Solid(Color::rgb(100, 40, 150))),
                ..Default::default()
            }
        }))?;
        self.root
            .color(theme.tokens.get_val().background)
            .width(px(900.))
            .height(px(600.))
            .display(flex())
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(24.));
        self.root
            .automation_id("metrics")
            .semantic_value(&self.metrics);
        self.card.configure(ctx, &theme, CardProps::default())?;
        self.card.width(px(320.)).automation_id("logical-owner");
        let phase = self.phase.clone();
        self.card_display = Some(DerivedCell::computed_eq([phase.dependency()], move || {
            if phase.get_val() == 4 {
                gfx_ui::lib::taffy::Display::None
            } else {
                gfx_ui::lib::taffy::Display::Flex
            }
        }));
        self.card.display(self.card_display.as_ref().unwrap());
        self.content.configure(ctx, &theme)?;
        self.copy.text("Logical Card".to_owned());
        let phase = self.phase.clone();
        ctx.provide_text_style(
            self.card.id(),
            Derived::computed_eq([phase.dependency()], move || {
                if phase.get_val() == 0 {
                    return TextStyle::default();
                }
                TextStyle {
                    font_size: Some(24.),
                    family: Some(Family::Name("Georgia")),
                    weight: Some(TextWeight::BOLD),
                    color: Some(Brush::Solid(Color::rgb(180, 20, 40))),
                    align: Some(TextAlign::Right),
                    ..Default::default()
                }
            }),
        )?;
        self.portal
            .configure_viewport(Some(&StateCell::new((900., 600.))));
        self.portal
            .content
            .root
            .configure(ctx, &theme, CardSectionProps::default())?;
        self.portal
            .content
            .root
            .position(absolute())
            .inset_left(px(450.))
            .inset_top(px(72.))
            .width(px(360.))
            .height(gfx_ui::lib::taffy::Dimension::auto())
            .automation_id("floating-footer");
        self.portal
            .content
            .text
            .text("Floating footer".to_owned())
            .automation_id("floating-text");
        let phase = self.phase.clone();
        ctx.provide_text_style(
            self.portal.content.id(),
            Derived::computed_eq([phase.dependency()], move || {
                if phase.get_val() != 3 {
                    return TextStyle::default();
                }
                TextStyle {
                    font_size: Some(22.),
                    family: Some(Family::Name("Consolas")),
                    weight: Some(TextWeight::SEMIBOLD),
                    color: Some(Brush::Solid(Color::rgb(20, 130, 70))),
                    align: Some(TextAlign::Left),
                    ..Default::default()
                }
            }),
        )?;
        self.reading = Some(
            ctx.text_style_reader(self.portal.content.id(), TextStyleScope::SelfAndAncestors)?,
        );
        self.controls
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(350.))
            .display(flex())
            .gap(px(16.));
        for (button, id, value) in [
            (&mut self.reset, "reset", 0),
            (&mut self.logical, "logical", 1),
            (&mut self.body, "body", 2),
            (&mut self.local, "local", 3),
            (&mut self.hidden, "hidden", 4),
        ] {
            let phase = self.phase.clone();
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: id,
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    phase.set(value);
                    Ok(())
                }),
            )?;
            button.automation_id(id);
        }
        Ok(())
    }
}
impl Showcase {
    fn record(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let reading = self.reading.as_ref().unwrap();
        reading.prepare(ctx)?;
        let source = reading.source();
        let value = source.get_ref();
        let text = &self.portal.content.text;
        let buffer = text.get_buffer();
        let attr = buffer.lines[0].attrs_list().defaults();
        self.metrics.set_if_changed(
            serde_json::json!({
                "font_size":text.get_font_size(),"line_height":text.get_line_height(),
                "weight":value.weight.unwrap_or(TextWeight::NORMAL).0,"resolved_weight":attr.weight.0,"family":format!("{:?}",attr.family),
                "align":format!("{:?}",value.align),"color":format!("{:?}",value.color),
                "phase":self.phase.get_val()
            })
            .to_string(),
        );
        Ok(())
    }
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (skin, mode, _) = appearance();
    let mut states = Vec::new();
    for phase in ["default", "logical", "body", "local", "hidden", "reset"] {
        if phase != "default" {
            ui.find_by_id(phase).await?.click().await?;
        }
        ui.move_mouse((890., 590.)).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(value)) = &snapshot
            .unique_node_by_automation_id("metrics")
            .unwrap()
            .value
        else {
            anyhow::bail!("missing computed text metrics")
        };
        let metrics: serde_json::Value = serde_json::from_str(value)?;
        anyhow::ensure!(
            metrics["font_size"]
                == if phase == "local" {
                    22.
                } else if phase == "body" || phase == "hidden" {
                    18.
                } else {
                    14.
                }
        );
        let mut rows = serde_json::Map::new();
        for id in ["logical-owner", "floating-footer", "floating-text"] {
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some(id));
            let Some(node) = node else {
                anyhow::ensure!(
                    phase == "hidden" && id == "logical-owner",
                    "missing native row: {id}"
                );
                continue;
            };
            let b = node.bounds;
            if phase == "hidden" {
                anyhow::ensure!(
                    if id == "logical-owner" {
                        b.height == 0.
                    } else {
                        b.height > 0.
                    },
                    "CSS hiding the logical owner changed physical Portal visibility"
                );
            }
            rows.insert(
                id.to_owned(),
                serde_json::json!({"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}),
            );
        }
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-portal-text-roots-{skin}-{mode}-{phase}.png"
        ))?;
        states.push(serde_json::json!({"phase":phase,"rows":rows,"metrics":metrics}));
    }
    std::fs::write(
        format!("artifacts/native-portal-text-roots-{skin}-{mode}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":skin,"mode":mode,"states":states,"capture_completed":true}),
        )? + "\n",
    )?;
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Showcase>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Portal text inheritance".into(),
        width: 900,
        height: 600,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    // The browser can resolve installed named fonts; native windows intentionally load only
    // explicitly supplied faces. Supply the same Windows families for this comparison.
    #[cfg(target_os = "windows")]
    {
        let fonts = std::path::PathBuf::from(
            std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()),
        )
        .join("Fonts");
        let paths = ["consola.ttf", "consolab.ttf", "georgia.ttf", "georgiab.ttf"]
            .map(|name| fonts.join(name));
        window = window.load_font_files(&paths.each_ref().map(|p| p.as_path()))?;
    }
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-portal-text").step(
                "Window body and Portal-local text stay independent",
                capture,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
