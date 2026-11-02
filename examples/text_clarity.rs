//! Primitive-only text acceptance: no component skin, popup, transform, filter or opacity group.
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
    },
    theme::{FONT_FAMILY, FONT_INTER},
};
#[path = "support/capture.rs"]
mod capture;
#[component(hierarchy:root {light {l1 l2 l3 l4} dark {d1 d2 d3 d4}},initialize:initialize)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    light: Rect,
    #[child]
    dark: Rect,
    #[child]
    l1: Text,
    #[child]
    l2: Text,
    #[child]
    l3: Text,
    #[child]
    l4: Text,
    #[child]
    d1: Text,
    #[child]
    d2: Text,
    #[child]
    d3: Text,
    #[child]
    d4: Text,
}
impl Scene {
    fn initialize(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(Color::WHITE);
        self.light
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(320.0))
            .height(px(220.0))
            .color(Color::WHITE);
        self.dark
            .position(absolute())
            .inset_left(px(320.0))
            .inset_top(px(0.0))
            .width(px(320.0))
            .height(px(220.0))
            .color(Color::rgb(10, 10, 10));
        for (text, id, label, size, line_height, weight, x, y, color) in [
            (
                &mut self.l1,
                "light-cancel",
                "Cancel",
                14.0,
                20.0,
                500,
                24.0,
                24.0,
                23,
            ),
            (
                &mut self.l2,
                "light-title",
                "Are you absolutely sure?",
                16.0,
                24.0,
                500,
                24.0,
                64.0,
                23,
            ),
            (
                &mut self.l3,
                "light-description",
                "This action cannot be undone.",
                14.0,
                20.0,
                400,
                24.0,
                104.0,
                115,
            ),
            (
                &mut self.l4,
                "light-fractional",
                "Cancel",
                14.0,
                20.0,
                500,
                24.5,
                144.5,
                23,
            ),
            (
                &mut self.d1,
                "dark-cancel",
                "Cancel",
                14.0,
                20.0,
                500,
                24.0,
                24.0,
                250,
            ),
            (
                &mut self.d2,
                "dark-title",
                "Are you absolutely sure?",
                16.0,
                24.0,
                500,
                24.0,
                64.0,
                250,
            ),
            (
                &mut self.d3,
                "dark-description",
                "This action cannot be undone.",
                14.0,
                20.0,
                400,
                24.0,
                104.0,
                163,
            ),
            (
                &mut self.d4,
                "dark-fractional",
                "Cancel",
                14.0,
                20.0,
                500,
                24.5,
                144.5,
                250,
            ),
        ] {
            text.text(label.to_owned())
                .family(FONT_FAMILY)
                .font_size(size)
                .line_height(line_height)
                .weight(TextWeight(weight))
                .color(Color::rgb(color, color, color))
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(y))
                .width(gfx_ui::lib::taffy::Dimension::fit_content())
                .automation_id(id);
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native text clarity".into(),
        width: 640,
        height: 220,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("primitive-text-clarity").step(
                "actual native text",
                |ui| async move {
                    ui.wait_for_id("light-cancel").visible().await?;
                    ui.render_frame().await?;
                    let metrics = capture::metrics(&ui.semantics_snapshot().await?);
                    std::fs::write(
                        "artifacts/native-text-clarity.json",
                        serde_json::to_string_pretty(&metrics)?,
                    )?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-text-clarity.png")?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
