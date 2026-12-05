use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    gfx_ui::{
        self,
        app::{AppRunner, RenderConfig, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::DynChildren,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        rendering::backend::{TextCompositeMode, TextSubpixelMode},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{path::PathBuf, time::Duration};

const SIZES: [(&str, ButtonSize); 4] = [
    ("xs", ButtonSize::Xs),
    ("sm", ButtonSize::Sm),
    ("default", ButtonSize::Default),
    ("lg", ButtonSize::Lg),
];
const VARIANTS: [(&str, ButtonVariant); 6] = [
    ("default", ButtonVariant::Default),
    ("outline", ButtonVariant::Outline),
    ("secondary", ButtonVariant::Secondary),
    ("ghost", ButtonVariant::Ghost),
    ("destructive", ButtonVariant::Destructive),
    ("link", ButtonVariant::Link),
];

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = parameters();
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
        theme.motion.set(MotionPolicy::Instant);
        self.root.width(pct(100.)).height(pct(100.));
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let buttons = self.root.handle();
        for (group, (origin, offset)) in [("integral", 0.0), ("fractional", 0.5)]
            .into_iter()
            .enumerate()
        {
            for (row, (size_name, size)) in SIZES.into_iter().enumerate() {
                for (col, (variant_name, variant)) in VARIANTS.into_iter().enumerate() {
                    let id = format!("{origin}-{size_name}-{variant_name}");
                    let theme = theme.clone();
                    let left = 24.0 + col as f32 * 142.0 + offset;
                    let top = 24.0 + (group * SIZES.len() + row) as f32 * 50.0 + offset;
                    buttons.push_with::<Button, _>(move |button, ctx| {
                        button.configure(
                            ctx,
                            &theme,
                            ButtonProps {
                                label: "Archive 12:45",
                                size,
                                variant,
                                ..Default::default()
                            },
                            ButtonEvents::default(),
                        )?;
                        button
                            .root
                            .position(absolute())
                            .inset_left(px(left))
                            .inset_top(px(top));
                        button.automation_id(id.clone());
                        button.label.automation_id(format!("ink-{id}"));
                        Ok(())
                    })?;
                }
            }
        }
        Ok(())
    }
}

fn parameters() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("ink-fractional-lg-link").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let box_for = |id: &str| {
        let bounds = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
        json!({ "x": bounds.x, "y": bounds.y, "width": bounds.width, "height": bounds.height })
    };
    let mut samples = Vec::new();
    for origin in ["integral", "fractional"] {
        for (size, _) in SIZES {
            for (variant, _) in VARIANTS {
                let id = format!("{origin}-{size}-{variant}");
                let root = box_for(&id);
                let label = box_for(&format!("ink-{id}"));
                samples.push(json!({ "id": id, "root": root, "label": label }));
            }
        }
    }
    let (style, mode) = parameters();
    let profile = std::env::var("SHADCN_FONT_RASTER").unwrap_or_else(|_| "native-gray".into());
    let dir = PathBuf::from(
        std::env::var_os("SHADCN_FONT_ARTIFACTS")
            .unwrap_or_else(|| "artifacts/button-font-raster".into()),
    );
    std::fs::create_dir_all(&dir)?;
    let base = dir.join(format!("{profile}-{style}-{mode}"));
    ui.screenshot_full()
        .await?
        .save(base.with_extension("png"))?;
    std::fs::write(
        base.with_extension("json"),
        serde_json::to_string_pretty(&json!({
            "style": style, "mode": mode, "profile": profile, "samples": samples,
        }))?,
    )?;
    println!("48 native Button labels captured for {profile}/{style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Button font matrix".into(),
        width: 900,
        height: 440,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-font-matrix").step("current native font paint", capture),
    );
    let mut rendering = RenderConfig::default();
    match std::env::var("SHADCN_FONT_RASTER")
        .as_deref()
        .unwrap_or("native-gray")
    {
        "native-gray" => {}
        "native-rgb" => rendering.text.subpixel_mode = TextSubpixelMode::Rgb,
        "native-raw" => rendering.text.composite_mode = TextCompositeMode::Srgb,
        value => anyhow::bail!("Unknown Button Font raster profile {value}"),
    }
    AppRunner::new(App { window })
        .render_config(rendering)
        .run(())
}
