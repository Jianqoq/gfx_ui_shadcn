use gfx_ui_shadcn::{
    card::{Card, CardHeader, CardProps, CardSectionProps},
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::Position,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

const BACKGROUND: Color = Color::rgb(232, 235, 239);
const MARKER: Color = Color::rgb(217, 55, 125);

#[component(hierarchy:root {outer relative}, initialize:initialize)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    outer: Row,
    #[child]
    relative: Row,
}

#[component(hierarchy:root {card {header {nested} direct}})]
struct Row {
    #[child]
    root: Rect,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    nested: Rect,
    #[child]
    direct: Rect,
}

fn profile() -> (Style, Mode) {
    let style = match std::env::var("SHADCN_STYLE").as_deref() {
        Ok("vega") => Style::Vega,
        _ => Style::Nova,
    };
    let mode = match std::env::var("SHADCN_MODE").as_deref() {
        Ok("dark") => Mode::Dark,
        _ => Mode::Light,
    };
    (style, mode)
}

impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let (style, mode) = profile();
        let theme = Theme::new(mode, style);
        self.root.color(BACKGROUND).flex_direction(flex_column());
        self.outer.configure(ctx, &theme, "outer", false)?;
        self.relative.configure(ctx, &theme, "relative", true)
    }
}

impl Row {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &str,
        make_containing_block: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.root.width(px(240.)).height(px(88.)).automation_id(id);
        self.card
            .margin_left(px(24.))
            .width(px(80.))
            .height(px(72.));
        if make_containing_block {
            self.card.position(Position::Relative);
        }
        self.card.configure(ctx, theme, CardProps::default())?;
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;

        let hits = StateCell::new(0_u32);
        self.root.semantic_value(&hits);
        for (marker, name, y) in [
            (self.direct.as_mut(), "direct", 30.),
            (self.nested.as_mut(), "nested", 50.),
        ] {
            marker
                .position(Position::Absolute)
                .inset_left(px(114.))
                .inset_top(px(y))
                .width(px(16.))
                .height(px(12.))
                .color(MARKER)
                .automation_id(format!("{id}-{name}"));
            let hits = hits.clone();
            marker.on_mouse_down(ctx, MouseButton::Left, move |_| {
                hits.set(hits.get_val() + 1);
                Ok(())
            });
        }
        Ok(())
    }
}

async fn check(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    for (row, x, count, pixel) in [
        ("outer", 114., 2., [217, 55, 125, 255]),
        ("relative", 138., 0., [232, 235, 239, 255]),
    ] {
        let root = ui.find_by_id(row).await?;
        let origin = root.snapshot().await?.bounds;
        for (name, y) in [("direct", 30.), ("nested", 50.)] {
            let id = format!("{row}-{name}");
            let b = snapshot
                .unique_node_by_automation_id(&id)
                .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?
                .bounds;
            anyhow::ensure!(
                (b.x - origin.x, b.y - origin.y, b.width, b.height) == (x, y, 16., 12.),
                "Incorrect positioning for {id}: {b:?}",
            );
            let point = (b.x + 4., b.y + 4.);
            let shot = ui
                .screenshot_logical((point.0 as u32, point.1 as u32, 1, 1))
                .await?;
            anyhow::ensure!(
                shot.rgba8()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|value| *value == pixel),
                "{id} rendered {:?} instead of {pixel:?}",
                shot.rgba8(),
            );
            ui.click(point, MouseButton::Left).await?;
        }
        let value = root.snapshot().await?.value;
        anyhow::ensure!(
            value == Some(AutomationValue::Number(count)),
            "{row} received {value:?} instead of {count} pointer events",
        );
    }
    std::fs::create_dir_all("artifacts")?;
    let (style, mode) = profile();
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-card-positioned-overflow-{style:?}-{mode:?}.png"
    ))?;
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native Card positioned overflow".into(),
        width: 240,
        height: 176,
        pixel_align: true,
        base_color: BACKGROUND,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("native-card-positioned-overflow")
            .step("Compare paint and dispatched pointer events", check),
    );
    AppRunner::new(Demo { window }).run(())
}
