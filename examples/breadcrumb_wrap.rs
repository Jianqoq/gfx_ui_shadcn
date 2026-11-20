//! Native GPU captures of wrapped Breadcrumb text at explicit device scale factors.
#[path = "support/breadcrumb_wrap_fixture.rs"]
mod fixture;

use fixture::Trails;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        rendering::capture::CaptureSize,
        semantics::SemanticRole,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;

const WIDTH: u32 = 560;
const HEIGHT: u32 = 580;
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

#[component(hierarchy:root {identifier words graphemes})]
pub struct CapturedScene {
    #[child]
    root: Rect,
    #[child]
    identifier: Trails,
    #[child]
    words: Trails,
    #[child]
    graphemes: Trails,
}

impl CapturedScene {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &Value,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(8.))
            .pad(px(16.))
            .color(theme.tokens.get_val().background);
        let width = state["width"].as_f64().unwrap() as f32;
        for (index, pair) in [&mut self.identifier, &mut self.words, &mut self.graphemes]
            .into_iter()
            .enumerate()
        {
            pair.configure(
                ctx,
                theme,
                state["parts"][2 * index]["text"].as_str().unwrap(),
            )?;
            pair.root.flex_shrink(0.0);
            pair.link.root.width(px(width));
            pair.page.root.width(px(width));
        }
        Ok(())
    }
}

struct Capture;

#[component(hierarchy:root {launch}, initialize:initialize)]
struct Controls {
    #[child]
    root: Rect,
    #[child]
    launch: Text,
    #[default(State::new(String::new()))]
    status: State<String>,
}

impl Controls {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.pad(px(16.));
        self.launch
            .text("Capture Breadcrumb".to_owned())
            .semantic_role(SemanticRole::Button)
            .automation_id("capture")
            .semantic_value(&self.status);
        self.launch.on_activated(ctx, |event| {
            event.sender().send(Capture)?;
            Ok(())
        });
        Ok(())
    }
}

impl WidgetInit for Controls {
    type Args<'a> = ();
}

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Controls>,
}

fn main() -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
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
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/breadcrumb-wrap-browser.json"
    ))?;
    let state = oracle["states"]
        .as_array()
        .unwrap()
        .iter()
        .find(|state| state["width"] == 148)
        .unwrap()
        .clone();
    let window = Window::new(WindowConfig {
        title: "Native Breadcrumb DPI capture".into(),
        width: 280,
        height: 96,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("breadcrumb-wrap").step(
            "Capture the wrapped labels at four explicit device scales",
            |ui| async move {
                ui.wait_for_id("capture").visible().await?;
                ui.find_by_id("capture").await?.click().await?;
                ui.wait_for_id("capture").value("done").await?;
                Ok(())
            },
        ),
    );
    AppRunner::new(Example { window })
        .on_message::<Capture>(move |_, app, _| {
            std::fs::create_dir_all("artifacts")?;
            for scale in SCALES {
                let image =
                    app.window
                        .capture_widget(CaptureSize::new(WIDTH, HEIGHT, scale)?, |ctx| {
                            let mut scene = CapturedScene::build(ctx)?;
                            scene.configure(ctx, &theme, &state)?;
                            Ok(scene)
                        })?;
                assert_eq!(
                    [image.width(), image.height()],
                    [WIDTH, HEIGHT].map(|size| (size as f32 * scale).ceil() as u32)
                );
                image.save(format!(
                    "artifacts/native-breadcrumb-wrap-{style}-{mode}-{scale}.png"
                ))?;
            }
            app.window
                .get_widget_mut()
                .unwrap()
                .status
                .set("done".to_owned());
            Ok(())
        })
        .run(())
}
