//! Native Marker link focus comparisons at explicit display scales.
use gfx_ui_shadcn::{
    focus_outline::FocusOutline,
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        rendering::capture::CaptureSize,
        var::State,
    },
    marker::{MarkerProps, MarkerRender},
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

const WIDTH: u32 = 328;
const HEIGHT: u32 = 100;
const SCALES: [(&str, f32); 4] = [("100", 1.), ("125", 1.25), ("150", 1.5), ("200", 2.)];

struct Capture;

fn profile() -> (String, String, Theme) {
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
    (style, mode, theme)
}

#[component(hierarchy:root { link outline })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    link: MarkerRender<TextLink>,
    #[child]
    #[overlay]
    outline: FocusOutline,
    #[default(State::new(String::new()))]
    status: State<String>,
}

impl Scene {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        paint_outline: bool,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column());
        theme.provide_text_style(ctx, self.id())?;
        self.link.root.configure(
            ctx,
            theme,
            None,
            TextLinkProps {
                label: "View files",
                href: Some("#files"),
                accessible_name: None,
            },
            TextLinkEvents::new(|_, _| Ok(())),
        )?;
        self.link.configure(ctx, theme, MarkerProps::default())?;
        self.link
            .position(absolute())
            .inset_left(px(29.25))
            .inset_top(px(34.5))
            .width(px(222.5))
            .automation_id("focus-target");
        // The live scene uses the link's own input-driven outline. Offscreen rendering has no
        // keyboard dispatch, so the capture explicitly enables the same production paint layer.
        if paint_outline {
            self.outline
                .configure(theme, self.link.geometry_handle(ctx)?, true);
        }
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.configure(ctx, &profile().2, false)?;
        self.root
            .automation_id("capture-status")
            .semantic_value(&self.status);
        ctx.register_command(
            self.id(),
            &Command::new(
                "marker-focus.capture",
                "Capture Marker focus scales",
                |event| {
                    event.sender().send(Capture)?;
                    Ok(())
                },
            ),
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let (style, mode, theme) = profile();
    let live_path = format!("artifacts/native-marker-focus-{style}-{mode}-live");
    let window = Window::new(WindowConfig {
        title: "Marker link focus".into(),
        width: WIDTH,
        height: HEIGHT,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("marker-focus").step("Capture keyboard focus", move |ui| {
            let live_path = live_path.clone();
            async move {
                ui.wait_for_id("focus-target")
                    .focused(false)
                    .visible()
                    .await?;
                ui.screenshot_full()
                    .await?
                    .save(format!("{live_path}-rest.png"))?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.wait_for_id("focus-target").focused(true).await?;
                ui.screenshot_full()
                    .await?
                    .save(format!("{live_path}-focus.png"))?;
                ui.click((290., 75.), MouseButton::Left).await?;
                ui.wait_for_id("focus-target").focused(false).await?;
                ui.screenshot_full()
                    .await?
                    .save(format!("{live_path}-blur.png"))?;
                ui.invoke_command("marker-focus.capture").await?;
                ui.wait_for_id("capture-status").value("done").await?;
                Ok(())
            }
        }),
    );
    AppRunner::new(Demo { window })
        .on_message::<Capture>(move |_, app, _| {
            for (name, scale) in SCALES {
                for paint_outline in [false, true] {
                    let image = app.window.capture_widget(
                        CaptureSize::new(WIDTH, HEIGHT, scale)?,
                        |ctx| {
                            let mut scene = Scene::build(ctx)?;
                            scene.configure(ctx, &theme, paint_outline)?;
                            Ok(scene)
                        },
                    )?;
                    let phase = if paint_outline { "focus" } else { "rest" };
                    image.save(format!(
                        "artifacts/native-marker-focus-{style}-{mode}-{name}-{phase}.png"
                    ))?;
                }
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
