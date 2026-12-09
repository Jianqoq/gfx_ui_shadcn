//! Real DX12 pointer input on two independently placed Scroll Bars sharing an axis.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::Display,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue},
        var::{State, WatchHandle},
    },
    scroll_area::{ScrollArea, ScrollAreaProps, ScrollBar, ScrollBarProps, ScrollOrientation},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

const REFERENCE: &str = "tests/fixtures/scroll-area-duplicate-browser.json";

fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_DUPLICATE_AXIS").unwrap_or_else(|_| "vertical".into()),
    )
}

#[component(hierarchy:area {extra})]
struct Panel {
    #[child]
    area: ScrollArea<Rect>,
    #[child]
    extra: ScrollBar,
}

#[component(hierarchy:root {panel reset status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    panel: Panel,
    #[child]
    reset: Button,
    #[child]
    status: Rect,
    #[default(None)]
    watch: Option<WatchHandle>,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, axis) = choice();
        let horizontal = axis == "horizontal";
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
        self.root
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let area = &mut self.panel.area;
        area.position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(px(240.))
            .height(px(160.))
            .automation_id("area");
        area.inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().border);
        area.border_radius(gfx_ui::props::BorderRadius::all(8.));
        area.configure(
            ctx,
            &theme,
            ScrollAreaProps {
                horizontal_scrollbar: horizontal,
                ..Default::default()
            },
        )?;
        area.content_mut()
            .width(px(if horizontal { 640. } else { 220. }))
            .height(px(if horizontal { 146. } else { 520. }));
        let base = if horizontal {
            &mut area.inner.horizontal
        } else {
            &mut area.inner.vertical
        };
        base.automation_id("base");
        base.thumb_mut().automation_id("base-thumb");
        let context = area.context();
        let extra = &mut self.panel.extra;
        extra.configure(
            ctx,
            &theme,
            &context,
            ScrollBarProps {
                orientation: if horizontal {
                    ScrollOrientation::Horizontal
                } else {
                    ScrollOrientation::Vertical
                },
                ..Default::default()
            },
        )?;
        let auto = gfx_ui::lib::taffy::LengthPercentageAuto::auto();
        if horizontal {
            extra
                .inset_left(px(28.))
                .inset_right(auto)
                .inset_top(px(83.))
                .inset_bottom(auto)
                .width(px(136.))
                .height(px(20.));
        } else {
            extra
                .inset_left(auto)
                .inset_right(px(68.))
                .inset_top(px(16.))
                .inset_bottom(auto)
                .width(px(20.))
                .height(px(112.));
        }
        extra.automation_id("extra");
        extra.thumb_mut().automation_id("extra-thumb");
        let value = State::new("[0.0,0.0]".to_owned());
        self.status
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .automation_id("status")
            .semantic_value(&value);
        self.watch = Some(
            context.watch_scroll(move |s| value.set(format!("[{},{}]", s.offset.0, s.offset.1))),
        );
        self.reset.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Reset",
                ..Default::default()
            },
            ButtonEvents::new(move |_| context.scroll_to(0., 0.).map(|_| ())),
        )?;
        self.reset
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(224.))
            .automation_id("reset");
        Ok(())
    }
}

fn position(b: AutomationBounds, horizontal: bool, fraction: f32) -> (f32, f32) {
    let (x, y) = if horizontal {
        (b.x + b.width * fraction, b.y + b.height / 2.)
    } else {
        (b.x + b.width / 2., b.y + b.height * fraction)
    };
    (x.floor(), y.floor())
}

async fn value(ui: &UiAutomation, horizontal: bool) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let status = snapshot
        .nodes
        .iter()
        .find(|n| n.automation_id.as_deref() == Some("status"))
        .and_then(|n| n.value.as_ref());
    let Some(AutomationValue::Text(offset)) = status else {
        anyhow::bail!("Missing viewport offset");
    };
    let mut lengths = Vec::new();
    let mut starts = Vec::new();
    for id in ["base-thumb", "extra-thumb"] {
        let bounds = snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(id) && n.visible)
            .ok_or_else(|| anyhow::anyhow!("Missing visible {id}"))?
            .bounds;
        lengths.push(if horizontal {
            bounds.width
        } else {
            bounds.height
        });
        starts.push(if horizontal { bounds.x } else { bounds.y });
    }
    Ok(json!({"offset":serde_json::from_str::<Value>(offset)?,"lengths":lengths,"starts":starts}))
}

async fn record(
    ui: &UiAutomation,
    horizontal: bool,
    prefix: &str,
    op: &str,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let state = value(ui, horizontal).await?;
    let frame = format!("{prefix}-{op}.png");
    ui.screenshot_full().await?.save(&frame)?;
    Ok(json!({"op":op,"frame":frame,"state":state}))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, axis) = choice();
    let scene = format!("duplicate-{axis}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    let horizontal = axis == "horizontal";
    ui.wait_for_id("base-thumb").visible().await?;
    ui.wait_for_id("extra-thumb").visible().await?;
    let reset = ui.find_by_id("reset").await?;
    let mut phases = vec![record(&ui, horizontal, &prefix, "initial").await?];
    for id in ["base", "extra"] {
        for action in ["wheel", "track", "track-drag", "thumb"] {
            reset.click().await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let reset_offset = value(&ui, horizontal).await?;
            anyhow::ensure!(
                [0, 1]
                    .into_iter()
                    .all(|axis| reset_offset["offset"][axis].as_f64() == Some(0.)),
                "Scroll reset did not settle"
            );
            let target = if action == "thumb" {
                format!("{id}-thumb")
            } else {
                id.to_owned()
            };
            let rect = ui.find_by_id(&target).await?.snapshot().await?.bounds;
            let point = position(rect, horizontal, if action == "thumb" { 0.5 } else { 0.72 });
            ui.move_mouse(point).await?;
            if action == "wheel" {
                let (x, y) = if horizontal { (-1., 0.) } else { (0., -1.) };
                ui.scroll(x, y).await?;
            } else {
                ui.mouse_down(MouseButton::Left).await?;
                if action == "thumb" || action == "track-drag" {
                    let moved = if horizontal {
                        (point.0 + 18., point.1)
                    } else {
                        (point.0, point.1 + 18.)
                    };
                    ui.move_mouse(moved).await?;
                }
                ui.mouse_up(MouseButton::Left).await?;
            }
            phases.push(record(&ui, horizontal, &prefix, &format!("{id}-{action}")).await?);
        }
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"scene":scene,"phases":phases,
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(REFERENCE)?))
        }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct DuplicateApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area with duplicate axis bars".into(),
        width: 540,
        height: 320,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("scroll-area-duplicate")
                .step("Shared axis pointer input", capture),
        );
    }
    AppRunner::new(DuplicateApp { window }).run(())
}
