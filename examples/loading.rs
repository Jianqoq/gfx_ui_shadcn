//! Native loading animation acceptance, including idle after hiding or disabling motion.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        animation::VisualTransition,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::StateCell,
    },
    skeleton::Skeleton,
    spinner::{Spinner, SpinnerProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use std::time::Duration;
#[component(hierarchy:root {heading block line short spinner_row {spinner label}})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    block: Skeleton,
    #[child]
    line: Skeleton,
    #[child]
    short: Skeleton,
    #[child]
    spinner_row: Rect,
    #[child]
    spinner: Spinner,
    #[child]
    label: Text,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        motion: &StateCell<VisualTransition>,
        visible: &StateCell<bool>,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let mut theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        theme.motion = motion.clone();
        self.root
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Loading states".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        for (skeleton, width, height) in [
            (&mut self.block, 320.0, 80.0),
            (&mut self.line, 280.0, 16.0),
            (&mut self.short, 180.0, 16.0),
        ] {
            skeleton.configure(ctx, &theme)?;
            skeleton
                .root
                .width(px(width))
                .height(px(height))
                .visible(visible);
        }
        self.spinner_row
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        self.spinner
            .configure(ctx, &theme, SpinnerProps::default())?;
        self.spinner.root.visible(visible);
        self.spinner.automation_id(format!("{prefix}-spinner"));
        self.label
            .text("Loading".to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        Ok(())
    }
}
#[component(hierarchy:root {panels {light dark} controls {visibility motion}})]
struct Loading {
    #[child]
    root: Rect,
    #[child]
    panels: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
    #[child]
    controls: Rect,
    #[child]
    visibility: Button,
    #[child]
    motion: Button,
}
impl WidgetInit for Loading {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let motion = StateCell::new(VisualTransition::Animated(Duration::from_millis(150)));
        let visible = StateCell::new(true);
        self.root
            .color(gfx_ui::Color::WHITE)
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_column());
        self.panels
            .width(pct(100.0))
            .flex_grow(1.0)
            .min_height(px(0.0))
            .flex_direction(flex_row());
        self.light
            .configure(ctx, Mode::Light, &motion, &visible, "light")?;
        self.dark
            .configure(ctx, Mode::Dark, &motion, &visible, "dark")?;
        self.controls
            .height(px(64.0))
            .pad(px(16.0))
            .flex_direction(flex_row())
            .gap(px(12.0));
        self.visibility.configure(
            ctx,
            &Theme::default(),
            ButtonProps {
                label: "Toggle visibility",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                visible.set(!visible.get_val());
                Ok(())
            }),
        )?;
        self.visibility.automation_id("toggle-visibility");
        self.motion.configure(
            ctx,
            &Theme::default(),
            ButtonProps {
                label: "Toggle motion",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                motion.set(if motion.get_val().duration().is_some() {
                    VisualTransition::Instant
                } else {
                    VisualTransition::Animated(Duration::from_millis(150))
                });
                Ok(())
            }),
        )?;
        self.motion.automation_id("toggle-motion");
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct LoadingApp {
    window: Window<Loading>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native loading".into(),
        width: 920,
        height: 400,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-loading").step(
                "Hidden and reduced-motion placeholders stop redrawing",
                |ui| async move {
                    ui.wait_for_id("light-spinner").visible().await?;
                    assert!(!ui.semantics_snapshot().await?.idle);
                    ui.find_by_id("toggle-visibility").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.find_by_id("toggle-motion").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.find_by_id("toggle-motion").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.find_by_id("toggle-visibility").await?.click().await?;
                    ui.wait_for_id("light-spinner").visible().await?;
                    assert!(!ui.semantics_snapshot().await?.idle);
                    ui.find_by_id("toggle-motion").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.move_mouse((900.0, 380.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-loading.png")?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(LoadingApp { window }).run(())
}
